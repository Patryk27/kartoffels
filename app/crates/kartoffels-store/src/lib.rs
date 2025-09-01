#![feature(duration_constructors_lite)]
#![feature(try_blocks)]

mod session;
mod sessions;
mod world;
mod worlds;

pub use self::session::*;
use self::sessions::*;
pub use self::world::*;
use self::worlds::*;
use anyhow::{Context, Result, anyhow};
use derivative::Derivative;
use kartoffels_world::prelude::{Clock as WorldClock, Config as WorldConfig};
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};
use tokio::sync::{mpsc, oneshot};
use tokio::{select, task};
use tracing::{Instrument, Span, debug, error, info};

#[derive(Debug)]
pub struct Store {
    tx: mpsc::Sender<(Span, Request)>,
    dir: Option<PathBuf>,
    testing: bool,
}

impl Store {
    const ERR: &'static str = "store has crashed";

    pub async fn open(dir: Option<&Path>, testing: bool) -> Result<Self> {
        info!("opening");

        let (tx, rx) = mpsc::channel(32);
        let dir = dir.map(Path::to_owned);

        task::spawn({
            let this = Actor {
                testing,
                sessions: Sessions::new(),
                worlds: Worlds::new(),
            };

            async move {
                let result = this.start(rx).await;

                if let Err(err) = result {
                    error!("store died: {err:?}");
                }
            }
        });

        Ok(Self { tx, dir, testing })
    }

    pub fn dir(&self) -> &Path {
        self.dir.as_deref().unwrap()
    }

    pub fn testing(&self) -> bool {
        self.testing
    }

    pub async fn ping(&self) -> Result<()> {
        self.send(|tx| Request::Ping { tx }).await
    }

    pub async fn create_session(&self) -> Result<Session> {
        self.send(|tx| Request::CreateSession { tx }).await
    }

    pub async fn get_session(&self, id: SessionId) -> Result<Session> {
        self.find_sessions(id)
            .await?
            .into_iter()
            .next()
            .with_context(|| format!("couldn't find session `{id}`"))
    }

    pub async fn find_sessions(
        &self,
        id: impl Into<Option<SessionId>>,
    ) -> Result<Vec<Session>> {
        self.send(|tx| Request::FindSessions { id: id.into(), tx })
            .await
    }

    pub async fn create_world(&self, config: WorldConfig) -> Result<World> {
        self.send(|tx| Request::CreateWorld { config, tx }).await?
    }

    pub async fn find_worlds(&self) -> Result<Vec<World>> {
        self.send(|tx| Request::FindWorlds { tx }).await
    }

    pub fn world_config(&self, name: &str) -> WorldConfig {
        if self.testing() {
            WorldConfig {
                clock: WorldClock::manual(),
                events: true,
                name: name.into(),
                seed: Some(Default::default()),
                ..Default::default()
            }
        } else {
            WorldConfig {
                events: true,
                name: name.into(),
                ..Default::default()
            }
        }
    }

    pub async fn shutdown(&self) -> Result<()> {
        self.send(|tx| Request::Shutdown { tx }).await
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

#[derive(Debug)]
struct Actor {
    testing: bool,
    sessions: Sessions,
    worlds: Worlds,
}

impl Actor {
    async fn start(
        mut self,
        mut rx: mpsc::Receiver<(Span, Request)>,
    ) -> Result<()> {
        loop {
            select! {
                request = rx.recv() => {
                    let (span, request) = request.context("store abandoned")?;

                    match self.handle(request).instrument(span).await {
                        ControlFlow::Continue(()) => {
                            continue;
                        }
                        ControlFlow::Break(()) => {
                            break Ok(());
                        }
                    }
                }

                _ = self.sessions.gc() => {}
                _ = self.worlds.gc() => {}
            }
        }
    }

    async fn handle(&mut self, request: Request) -> ControlFlow<(), ()> {
        debug!(?request, "handling request");

        match request {
            Request::Ping { tx } => {
                _ = tx.send(());
            }

            Request::CreateSession { tx } => {
                _ = tx.send(self.sessions.create(self.testing));
            }

            Request::FindSessions { id, tx } => {
                _ = tx.send(self.sessions.find(id));
            }

            Request::CreateWorld { config, tx } => {
                _ = tx.send(self.worlds.create(self.testing, config).await);
            }

            Request::FindWorlds { tx } => {
                _ = tx.send(self.worlds.find().await);
            }

            Request::Shutdown { tx } => {
                info!("shutting down");

                _ = tx.send(());

                return ControlFlow::Break(());
            }
        }

        ControlFlow::Continue(())
    }
}

#[derive(Derivative)]
#[derivative(Debug)]
enum Request {
    Ping {
        #[derivative(Debug = "ignore")]
        tx: oneshot::Sender<()>,
    },

    CreateSession {
        #[derivative(Debug = "ignore")]
        tx: oneshot::Sender<Session>,
    },

    FindSessions {
        id: Option<SessionId>,
        #[derivative(Debug = "ignore")]
        tx: oneshot::Sender<Vec<Session>>,
    },

    CreateWorld {
        config: WorldConfig,
        #[derivative(Debug = "ignore")]
        tx: oneshot::Sender<Result<World>>,
    },

    FindWorlds {
        #[derivative(Debug = "ignore")]
        tx: oneshot::Sender<Vec<World>>,
    },

    Shutdown {
        #[derivative(Debug = "ignore")]
        tx: oneshot::Sender<()>,
    },
}
