use crate::ViewCtrl;
use anyhow::Result;
use kartoffels_world::prelude as w;
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;
use tracing::debug;

pub async fn draw(
    view: &ViewCtrl,
    world: &w::World,
    draw: impl AsyncFnOnce(ChaCha8Rng, w::MapBuilder) -> Result<w::Map>,
) -> Result<()> {
    let rng = {
        #[cfg(feature = "testing")]
        let seed = Default::default();

        #[cfg(not(feature = "testing"))]
        let seed = rand::random();

        debug!(?seed, "building world");

        ChaCha8Rng::from_seed(seed)
    };

    let (map, rx) = w::MapBuilder::new();
    let map = (draw)(rng, map);

    #[cfg(feature = "testing")]
    {
        _ = (view, rx);

        world.set_map(map.await?).await?;
    }

    #[cfg(not(feature = "testing"))]
    {
        use anyhow::Error;
        use kartoffels_tui::theme;
        use tokio::{time, try_join};

        let mut rx = rx;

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
    }

    Ok(())
}
