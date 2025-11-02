use super::Snapshot;
use crate::World;
use anyhow::{Context, Result};
use std::sync::Arc;
use tokio::sync::watch;
use tokio_stream::StreamExt;
use tokio_stream::wrappers::WatchStream;

#[derive(Debug)]
pub struct SnapshotStream {
    stream: WatchStream<Arc<Snapshot>>,
}

impl SnapshotStream {
    pub(crate) fn new(tx: &watch::Sender<Arc<Snapshot>>) -> Self {
        Self {
            stream: WatchStream::new(tx.subscribe()),
        }
    }

    pub async fn next(&mut self) -> Result<Arc<Snapshot>> {
        self.stream.next().await.context(World::CRASHED)
    }
}
