use crate::{MatchMode, MatchTheme};
use anyhow::{Context, Result};
use derivative::Derivative;
use kartoffels_store::Store;
use kartoffels_world::prelude as w;
use tokio::sync::{mpsc, oneshot};
use tokio::{select, task};
use tracing::{Span, error, info, instrument};

#[derive(Clone, Debug)]
pub struct Match {
    tx: mpsc::Sender<(Span, Request)>,
    world: w::Handle,
}

impl Match {
    #[instrument]
    pub fn new(mode: MatchMode, theme: MatchTheme, store: &Store) -> Self {
        info!("creating");

        let (tx, rx) = mpsc::channel(128);

        let world = kartoffels_world::create(w::Config {
            clock: w::Clock::Normal,
            events: false,
            map: w::Map::default(),
            policy: w::Policy {
                allow_breakpoints: false,
                auto_respawn: false,
                max_alive_bots: 128,
                max_queued_bots: 128,
            },
            seed: None,
        });

        task::spawn({
            async move {
                if let Err(err) = main(mode, theme, rx).await {
                    error!(?mode, ?theme, "match ctrl died: {err:?}");
                }
            }
        });

        Self { tx, world }
    }
}

#[instrument(skip(rx))]
async fn main(
    mode: MatchMode,
    theme: MatchTheme,
    mut rx: mpsc::Receiver<(Span, Request)>,
) -> Result<()> {
    loop {
        select! {
            request = rx.recv() => {
                let (_span, _request) = request.context("match ctrl abandoned")?;

                todo!();
            }
        }
    }
}

#[derive(Derivative)]
#[derivative(Debug)]
enum Request {
    Ping {
        #[derivative(Debug = "ignore")]
        tx: oneshot::Sender<()>,
    },
}
