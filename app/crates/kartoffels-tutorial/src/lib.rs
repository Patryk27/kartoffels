mod ctrl;
mod end;

use anyhow::Result;
use kartoffels_config::Config;
use kartoffels_iface::Frame;
use kartoffels_auth::{Session};
use kartoffels_worlds::Worlds;
use tracing::debug;

pub async fn run(
    config: &Config,
    worlds: &Worlds,
    session: &Session,
    frame: &mut Frame,
) -> Result<()> {
    debug!("run()");

    let finished = kartoffels_board::run(config, session, frame, |ctrl| {
        ctrl::run(worlds, ctrl)
    })
    .await?;

    if finished.unwrap_or(false) {
        end::run(config, frame).await?;
    }

    Ok(())
}
