use crate::{MatchMode, MatchTheme};
use anyhow::{Context, Result, anyhow};
use derivative::Derivative;
use kartoffels_world::prelude as w;
use tokio::sync::{mpsc, oneshot};
use tokio::{select, task};
use tracing::{Span, error, info, instrument};

#[derive(Clone, Debug)]
pub struct Match {
    tx: mpsc::Sender<(Span, Request)>,
    mode: MatchMode,
    theme: MatchTheme,
    world: w::World,
}

impl Match {
    const ERR: &str = "match has crashed";

    #[instrument]
    pub fn new(mode: MatchMode, theme: MatchTheme) -> Self {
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
                    error!(?mode, ?theme, ?err, "match crashed");
                }
            }
        });

        Self {
            tx,
            mode,
            theme,
            world,
        }
    }

    pub fn mode(&self) -> MatchMode {
        self.mode
    }

    pub fn theme(&self) -> MatchTheme {
        self.theme
    }

    pub async fn ping(&self) -> Result<()> {
        self.send(|tx| Request::Ping { tx }).await
    }

    async fn send<T>(
        &self,
        req: impl FnOnce(oneshot::Sender<T>) -> Request,
    ) -> Result<T> {
        let (tx, rx) = oneshot::channel();

        self.send_ex(req(tx)).await?;

        rx.await.context(Self::ERR)
    }

    async fn send_ex(&self, req: Request) -> Result<()> {
        self.tx
            .send((Span::current(), req))
            .await
            .map_err(|_| anyhow!("{}", Self::ERR))?;

        Ok(())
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
                let (_span, _request) = request.context("match abandoned")?;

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
