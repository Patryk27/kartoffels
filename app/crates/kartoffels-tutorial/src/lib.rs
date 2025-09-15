mod ctrl;
mod end;

use anyhow::Result;
use kartoffels_iface::Frame;
use kartoffels_store::{Session, Store};
use tracing::debug;

pub async fn run(
    store: &Store,
    sess: &Session,
    frame: &mut Frame,
) -> Result<()> {
    debug!("run()");

    let finished = kartoffels_board::run(store, sess, frame, |ctrl| {
        ctrl::run(store, ctrl)
    })
    .await?;

    if finished.unwrap_or(false) {
        end::run(store, frame).await?;
    }

    Ok(())
}
