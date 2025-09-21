mod bgmap;
mod error;
mod index;

use self::bgmap::*;
use crate::System;
use anyhow::Result;
use futures_util::FutureExt;
use kartoffels_auth::{Session, UserPublicKey};
use kartoffels_config::Config;
use kartoffels_matches::Matches;
use kartoffels_tui::{Abort, Frame};
use kartoffels_worlds::Worlds;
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
) -> Result<()> {
    _ = frame.init().await;

    let session = system.auth.sign_in(key.as_ref(), true).await?;

    let result = {
        let span =
            info_span!(parent: Span::none(), "session", id=%session.id());

        async {
            let session = main(
                &system.config,
                &system.matches,
                &system.worlds,
                &session,
                &mut frame,
            );

            let session = AssertUnwindSafe(session).catch_unwind();
            let session = pin!(session);

            select! {
                result = session => {
                    match &result {
                        Ok(result) => {
                            info!(?result, "session finished");
                        }
                        Err(err) => {
                            if let Some(err) = err.downcast_ref::<String>() {
                                info!(?err, "session crashed");
                            } else if let Some(err) = err.downcast_ref::<&'static str>() {
                                info!(?err, "session crashed");
                            } else {
                                info!("session crashed");
                            }
                        }
                    }

                    Some(result)
                },

                _ = shutdown.cancelled() => {
                    info!("session aborted: server is shutting down");
                    None
                },
            }
        }
        .instrument(span)
        .await
    };

    _ = frame.destroy().await;

    match result {
        Some(Ok(_)) => {
            //
        }

        Some(Err(_)) => {
            _ = frame.send("ouch, the game has crashed\r\n".into()).await;
        }

        None => {
            _ = frame
                .send("ouch, the server is shutting down\r\n".into())
                .await;
        }
    }

    Ok(())
}

async fn main(
    config: &Config,
    matches: &Matches,
    worlds: &Worlds,
    session: &Session,
    frame: &mut Frame,
) -> Result<()> {
    let bg = BgMap::new(config, frame);

    loop {
        match index::run(config, matches, worlds, session, frame, &bg).await {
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
