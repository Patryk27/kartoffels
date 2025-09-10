mod bgmap;
mod error;
mod index;

use self::bgmap::BgMap;
use anyhow::Result;
use futures_util::FutureExt;
use kartoffels_iface::{Abort, Frame};
use kartoffels_store::{Session, Store, UserPublicKey};
use std::panic::AssertUnwindSafe;
use std::pin::pin;
use std::sync::Arc;
use tokio::select;
use tokio_util::sync::CancellationToken;
use tracing::info;

pub fn init() {
    BgMap::init();
}

pub async fn run(
    store: Arc<Store>,
    mut frame: Frame,
    shutdown: CancellationToken,
    key: Option<UserPublicKey>,
) -> Result<()> {
    _ = frame.init().await;

    let sess = store.authorize(key).await?;

    let result = {
        let sess = main(&store, &sess, &mut frame);
        let sess = AssertUnwindSafe(sess).catch_unwind();
        let sess = pin!(sess);

        select! {
            result = sess => Some(result),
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

async fn main(store: &Store, sess: &Session, frame: &mut Frame) -> Result<()> {
    let bg = BgMap::new(store, frame);

    loop {
        match index::run(store, sess, frame, &bg).await {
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
