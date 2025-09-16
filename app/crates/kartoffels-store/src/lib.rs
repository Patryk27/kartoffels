#![feature(duration_constructors_lite)]
#![feature(try_blocks)]

mod config;
mod migrations;
mod session;
mod sessions;
mod user;
mod users;
mod world;
mod worlds;

pub use self::config::*;
pub use self::session::*;
use self::sessions::*;
pub use self::user::*;
use self::users::*;
pub use self::world::*;
use self::worlds::*;
use anyhow::{Context, Result, anyhow};
use derivative::Derivative;
use kartoffels_world::prelude::{Clock as WorldClock, Config as WorldConfig};
use rusqlite::Connection;
use std::ops::ControlFlow;
use std::path::Path;
use tokio::sync::{mpsc, oneshot};
use tokio::{select, task};
use tracing::{Instrument, Span, debug, error, info};

#[derive(Clone, Debug)]
pub struct Store {
    tx: mpsc::Sender<(Span, Request)>,
    testing: bool,
}

impl Store {
    const ERR: &'static str = "store has crashed";

    pub async fn new(file: Option<&Path>, testing: bool) -> Result<Self> {
        info!("creating");

        let mut db = if let Some(file) = file {
            Connection::open(file)?
        } else {
            Connection::open_in_memory()?
        };

        migrations::run(&mut db).context("Couldn't migrate database")?;

        let (tx, rx) = mpsc::channel(128);

        task::spawn({
            let this = Actor {
                db,
                config: Config::new(),
                users: Users::new(),
                sessions: Sessions::new(testing),
                worlds: Worlds::new(testing),
            };

            async move {
                info!("ready");

                if let Err(err) = this.start(rx).await {
                    error!("store died: {err:?}");
                }
            }
        });

        Ok(Self { tx, testing })
    }

    pub fn testing(&self) -> bool {
        self.testing
    }

    pub async fn ping(&self) -> Result<()> {
        self.send(|tx| Request::Ping { tx }).await
    }

    pub async fn get_config<T>(&self) -> Result<Option<T>>
    where
        T: Configurable,
    {
        let raw = self
            .send(|tx| Request::GetConfig { tx, key: T::KEY })
            .await??;

        if let Some(raw) = raw {
            serde_json::from_str(&raw).map(Some).with_context(|| {
                format!("couldn't deserialize config `{}`", T::KEY)
            })
        } else {
            Ok(None)
        }
    }

    pub async fn get_config_or_insert<T>(
        &self,
        f: impl FnOnce() -> Result<T> + Send + 'static,
    ) -> Result<T>
    where
        T: Configurable,
    {
        let raw = self
            .send(|tx| Request::GetConfigOrInsert {
                tx,
                key: T::KEY,
                or_insert: Box::new(|| {
                    serde_json::to_string(&f()?)
                        .context("couldn't serialize config")
                }),
            })
            .await??;

        serde_json::from_str(&raw).with_context(|| {
            format!("couldn't deserialize config `{}`", T::KEY)
        })
    }

    pub async fn authorize(
        &self,
        key: Option<UserPublicKey>,
    ) -> Result<Session> {
        self.send(|tx| Request::Authorize { tx, key }).await?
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
        self.send(|tx| Request::FindSessions { tx, id: id.into() })
            .await
    }

    pub async fn create_world(
        &self,
        name: &str,
        config: WorldConfig,
    ) -> Result<World> {
        self.send(|tx| Request::CreateWorld {
            tx,
            name: name.into(),
            config,
        })
        .await?
    }

    pub async fn find_world(&self, name: &str) -> Result<Option<World>> {
        let worlds = self
            .send(|tx| Request::FindWorlds {
                name: Some(name.into()),
                tx,
            })
            .await?;

        Ok(worlds.into_iter().next())
    }

    pub async fn find_worlds(&self) -> Result<Vec<World>> {
        self.send(|tx| Request::FindWorlds { name: None, tx }).await
    }

    pub fn world_config(&self) -> WorldConfig {
        if self.testing {
            WorldConfig {
                clock: WorldClock::manual(),
                events: true,
                seed: Some(Default::default()),
                ..Default::default()
            }
        } else {
            WorldConfig {
                events: true,
                ..Default::default()
            }
        }
    }

    pub async fn close(&self) -> Result<()> {
        self.send(|tx| Request::Close { tx }).await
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
    db: Connection,
    config: Config,
    users: Users,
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

            Request::GetConfig { tx, key } => {
                _ = tx.send(self.config.get(&mut self.db, key));
            }

            Request::GetConfigOrInsert { tx, key, or_insert } => {
                _ = tx.send(self.config.get_or_insert(
                    &mut self.db,
                    key,
                    or_insert,
                ));
            }

            Request::Authorize { tx, key } => {
                _ = tx.send(
                    try {
                        let id = if let Some(key) = key {
                            info!(?key, "authorizing user");

                            Some(self.users.get_or_insert(&mut self.db, &key)?)
                        } else {
                            None
                        };

                        if let Some(id) = id {
                            self.users.touch(&mut self.db, id)?;
                        }

                        self.sessions.create(id)
                    },
                );
            }

            Request::FindSessions { id, tx } => {
                _ = tx.send(self.sessions.find(id));
            }

            Request::CreateWorld { tx, name, config } => {
                _ = tx.send(self.worlds.create(name, config).await);
            }

            Request::FindWorlds { tx, name } => {
                _ = tx.send(self.worlds.find(name).await);
            }

            Request::Close { tx } => {
                info!("closing");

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

    GetConfig {
        #[derivative(Debug = "ignore")]
        tx: oneshot::Sender<Result<Option<String>>>,
        key: &'static str,
    },

    GetConfigOrInsert {
        #[derivative(Debug = "ignore")]
        tx: oneshot::Sender<Result<String>>,
        key: &'static str,
        #[derivative(Debug = "ignore")]
        or_insert: Box<dyn FnOnce() -> Result<String> + Send>,
    },

    Authorize {
        #[derivative(Debug = "ignore")]
        tx: oneshot::Sender<Result<Session>>,
        key: Option<UserPublicKey>,
    },

    FindSessions {
        #[derivative(Debug = "ignore")]
        tx: oneshot::Sender<Vec<Session>>,
        id: Option<SessionId>,
    },

    CreateWorld {
        #[derivative(Debug = "ignore")]
        tx: oneshot::Sender<Result<World>>,
        name: String,
        config: WorldConfig,
    },

    FindWorlds {
        #[derivative(Debug = "ignore")]
        tx: oneshot::Sender<Vec<World>>,
        name: Option<String>,
    },

    Close {
        #[derivative(Debug = "ignore")]
        tx: oneshot::Sender<()>,
    },
}
