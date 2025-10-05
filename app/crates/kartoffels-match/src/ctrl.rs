use super::db;
use crate::MatchId;
use anyhow::{Result, anyhow};
use kartoffels_database::Database;
use kartoffels_world::prelude::{BotId, Ctrl, Event, EventEnvelope, WorldMut};
use std::time::Duration;
use tokio::sync::mpsc;
use tokio::task::JoinHandle;
use tokio::{runtime, task};
use tracing::{Instrument, error};

#[derive(Debug)]
pub struct WorldCtrl {
    rt: runtime::Handle,
    tx: mpsc::Sender<BotId>,
}

impl WorldCtrl {
    pub fn new(db: Database, match_id: MatchId) -> Self {
        let (tx, mut rx) = mpsc::channel(64);

        let task: JoinHandle<Result<()>> = task::spawn(
            async move {
                while let Some(bot_id) = rx.recv().await {
                    let mut tx = db.begin().await?;

                    db::inc_score(&mut tx, match_id, bot_id).await?;

                    tx.commit().await?;
                }

                Ok(())
            }
            .in_current_span(),
        );

        task::spawn(
            async move {
                if let Err(err) = task.await {
                    error!(?err, "database channel closed");
                }
            }
            .in_current_span(),
        );

        Self {
            rt: runtime::Handle::current(),
            tx,
        }
    }
}

impl Ctrl for WorldCtrl {
    fn handle(
        &mut self,
        world: &mut WorldMut,
        event: EventEnvelope,
    ) -> Result<()> {
        match event.event {
            Event::BotKilled { by: Some(by), .. } => {
                world.inc_score(by);

                let update = self.rt.block_on(
                    self.tx.send_timeout(by, Duration::from_millis(100)),
                );

                if update.is_err() {
                    return Err(anyhow!(
                        "couldn't update score in the database, channel closed"
                    ));
                }
            }

            _ => {
                //
            }
        }

        Ok(())
    }
}
