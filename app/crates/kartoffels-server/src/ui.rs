mod bgmap;
mod error;
mod index;

use self::bgmap::*;
use crate::System;
use anyhow::{Context, Result, anyhow};
use futures_util::FutureExt;
use kartoffels_auth::{Session, UserPublicKey};
use kartoffels_ui::{Abort, ErrorExt, Frame};
use std::panic::AssertUnwindSafe;
use std::pin::pin;
use tokio::select;
use tokio_util::sync::CancellationToken;
use tracing::{Instrument, Span, info, info_span};

pub fn init() {
    BgMap::init();
}

pub async fn run(
    system: System,
    mut frame: Frame,
    shutdown: CancellationToken,
    key: Option<UserPublicKey>,
) {
    _ = frame.init().await;

    let mut span = Span::current();

    let result: Result<()> = try {
        let session = system
            .auth
            .sign_in(key.as_ref())
            .await
            .context("couldn't sign in")?;

        span = info_span!(parent: Span::none(), "session", id=%session.id());

        let session = main(&system, &session, &mut frame);
        let session = AssertUnwindSafe(session).catch_unwind();
        let session = session.instrument(span.clone());
        let session = pin!(session);

        let result = select! {
            result = session => result,
            _ = shutdown.cancelled() => Ok(Ok(())),
        };

        result.map_err(|err| {
            if let Some(err) = err.downcast_ref::<String>() {
                anyhow!("task panicked: {err}")
            } else if let Some(err) = err.downcast_ref::<&'static str>() {
                anyhow!("task panicked: {err}")
            } else {
                anyhow!("task panicked")
            }
        })??
    };

    _ = frame.destroy().await;

    // ---

    match result {
        Ok(()) => {
            info!(parent: span, "session finished");

            if shutdown.is_cancelled() {
                _ = frame
                    .send("ouch, server is shutting down\r\n".into())
                    .await;
            }
        }

        Err(err) => {
            info!(parent: span, ?err, "session crashed");

            let err = err.to_fmt_string().replace("\n", "\r\n");

            _ = frame
                .send(
                    format!("ouch, your session has crashed:\r\n{err}\r\n")
                        .into(),
                )
                .await;
        }
    }
}

async fn main(
    system: &System,
    session: &Session,
    frame: &mut Frame,
) -> Result<()> {
    let bg = BgMap::new(frame);

    loop {
        match index::run(
            &system.challenges,
            &system.sandbox,
            &system.tutorial,
            session,
            frame,
            &bg,
        )
        .await
        {
            Ok(_) => {
                return Ok(());
            }

            Err(err) => match err.downcast::<Abort>() {
                Ok(_) => {
                    return Ok(());
                }
                Err(err) => {
                    error::run(frame, &bg, err).await?;
                }
            },
        }
    }
}
