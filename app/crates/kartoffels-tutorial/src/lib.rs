mod ctrl;
mod end;

use anyhow::Result;
use kartoffels_auth::Session;
use kartoffels_ui::Frame;
use kartoffels_worlds::Worlds;
use tracing::debug;

#[derive(Clone, Debug)]
pub struct Tutorial {
    worlds: Worlds,
}

impl Tutorial {
    pub fn new(worlds: Worlds) -> Self {
        Self { worlds }
    }

    pub async fn run(
        &self,
        session: &Session,
        frame: &mut Frame,
    ) -> Result<()> {
        debug!("run()");

        let finished = kartoffels_world_ui::run(session, frame, |view| {
            ctrl::run(&self.worlds, view)
        })
        .await?;

        if finished.unwrap_or(false) {
            end::run(frame).await?;
        }

        Ok(())
    }
}
