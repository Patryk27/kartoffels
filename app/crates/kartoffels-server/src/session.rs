mod bgmap;
mod error;
mod index;

use self::bgmap::BgMap;
use anyhow::Result;
use futures_util::FutureExt;
use kartoffels_auth::{Auth, Session, UserPublicKey};
use kartoffels_config::Config;
use kartoffels_iface::{Abort, Frame};
use kartoffels_matches::Matches;
use kartoffels_worlds::Worlds;
use std::panic::AssertUnwindSafe;
use std::pin::pin;
use tokio::select;
use tokio_util::sync::CancellationToken;
use tracing::info;

pub fn init() {
    BgMap::init();
}

#[derive(Clone, Debug)]
pub struct SessionContext {
    pub auth: Auth,
    pub config: Config,
    pub matches: Matches,
    pub worlds: Worlds,
}

pub async fn run(
    ctxt: SessionContext,
    mut frame: Frame,
    shutdown: CancellationToken,
    key: Option<UserPublicKey>,
) -> Result<()> {
    _ = frame.init().await;

    let session = ctxt.auth.login(key).await?;

    let result = {
        let session =
            main(&ctxt.config, &ctxt.matches, &ctxt.worlds, &session, &mut frame);

        let session = AssertUnwindSafe(session).catch_unwind();
        let session = pin!(session);

        select! {
            result = session => Some(result),
            _ = shutdown.cancelled() => None,
        }
    };

    _ = frame.destroy().await;

    match result {
        Some(Ok(result)) => {
            info!(?result, "session finished");
        }

        Some(Err(err)) => {
            if let Some(err) = err.downcast_ref::<String>() {
                info!(?err, "session crashed");
            } else {
                info!("session crashed");
            }

            _ = frame.send("ouch, the game has crashed\r\n".into()).await;
        }

        None => {
            info!("session aborted: server is shutting down");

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
