use crate::ViewCtrl;
use anyhow::{Error, Result};
use kartoffels_config::Config;
use kartoffels_tui::theme;
use kartoffels_world::prelude as w;
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;
use tokio::{time, try_join};
use tracing::debug;

pub async fn draw(
    config: &Config,
    view: &ViewCtrl,
    world: &w::World,
    draw: impl AsyncFnOnce(ChaCha8Rng, w::MapBuilder) -> Result<w::Map>,
) -> Result<()> {
    let rng = {
        let seed = if config.testing() {
            Default::default()
        } else {
            rand::random()
        };

        debug!(?seed, "building world");

        ChaCha8Rng::from_seed(seed)
    };

    let (map, mut rx) = w::MapBuilder::new();
    let map = (draw)(rng, map);

    if config.testing() {
        drop(rx);

        world.set_map(map.await?).await?;

        return Ok(());
    }

    let progress = async {
        while let Some(msg) = rx.recv().await {
            if let Some(label) = msg.label {
                view.set_label(Some(format!("building:{label}"))).await?;
            }

            world.set_map(msg.map).await?;

            time::sleep(theme::FRAME_TIME).await;
        }

        Ok(())
    };

    let (map, _) = try_join!(map, progress).map_err(|err: Error| err)?;

    world.set_map(map).await?;

    time::sleep(2 * theme::FRAME_TIME).await;

    Ok(())
}
