mod world;

pub use self::world::*;
use anyhow::{Context, Result, anyhow};
use derivative::Derivative;
use kartoffels_config::Config;
use kartoffels_utils::Id;
use kartoffels_world::prelude as w;
use std::collections::{HashMap, hash_map};
use tokio::sync::{mpsc, oneshot};
use tokio::task;
use tracing::{Instrument, Span, debug, error, info, info_span};

#[derive(Clone, Debug)]
pub struct Worlds {
    tx: mpsc::Sender<(Span, Request)>,
    testing: bool,
}

impl Worlds {
    const ERR: &str = "world manager has crashed";

    pub fn new(config: &Config, max_worlds: usize) -> Self {
        let (tx, rx) = mpsc::channel(128);

        let this = Actor {
            tx: tx.downgrade(),
            testing: config.testing(),
            max_worlds,
            next_id: Id::new(1),
            worlds: Default::default(),
        };

        task::spawn(async move {
            if let Err(err) = this.main(rx).await {
                error!(?err, "world manager crashed");
            }
        });

        Self {
            tx,
            testing: config.testing(),
        }
    }

    pub fn config(&self) -> w::Config {
        if self.testing {
            w::Config {
                clock: w::Clock::manual(),
                events: true,
                seed: Some(Default::default()),
                ..Default::default()
            }
        } else {
            w::Config {
                events: true,
                ..Default::default()
            }
        }
    }

    pub async fn create(&self, config: w::Config) -> Result<World> {
        self.send(|tx| Request::Create { tx, config }).await?
    }

    pub async fn list(&self) -> Result<Vec<World>> {
        self.send(|tx| Request::List { tx }).await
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
    tx: mpsc::WeakSender<(Span, Request)>,
    testing: bool,
    max_worlds: usize,
    next_id: Id,
    worlds: HashMap<WorldId, w::World>,
}

impl Actor {
    async fn main(
        mut self,
        mut rx: mpsc::Receiver<(Span, Request)>,
    ) -> Result<()> {
        loop {
            let (span, request) = rx.recv().await.context(Worlds::ERR)?;

            async {
                match request {
                    Request::Create { tx, config } => {
                        _ = tx.send(self.create(config).await);
                    }
                    Request::List { tx } => {
                        _ = tx.send(self.list());
                    }
                    Request::Release { id } => {
                        self.release(id);
                    }
                }
            }
            .instrument(span)
            .await
        }
    }

    async fn create(&mut self, config: w::Config) -> Result<World> {
        debug!(?config, "creating world");

        if self.worlds.len() >= self.max_worlds {
            return Err(anyhow!("ouch, the server is currently overloaded"));
        }

        let (id, entry) = loop {
            let id = WorldId::new(if self.testing {
                self.next_id.fetch_inc()
            } else {
                rand::random()
            });

            if let hash_map::Entry::Vacant(entry) = self.worlds.entry(id) {
                break (id, entry);
            }
        };

        let handle = {
            let span = Span::current();

            task::spawn_blocking(move || {
                let span = info_span!(parent: &span, "world", %id);
                let _span = span.entered();

                kartoffels_world::create(config)
            })
            .await?
        };

        let entry = entry.insert(handle.clone());

        info!(?id, "world created");

        let world = World::new(id, entry.clone()).on_drop({
            let tx = self.tx.clone();

            move |id| {
                if let Some(tx) = tx.upgrade() {
                    _ = tx.send((Span::current(), Request::Release { id }));
                }
            }
        });

        Ok(world)
    }

    fn list(&self) -> Vec<World> {
        self.worlds
            .iter()
            .map(|(id, entry)| World::new(*id, entry.clone()))
            .collect()
    }

    fn release(&mut self, id: WorldId) {
        debug!(?id, "world released");

        self.worlds.remove(&id);
    }
}

#[derive(Derivative)]
#[derivative(Debug)]
enum Request {
    Create {
        #[derivative(Debug = "ignore")]
        tx: oneshot::Sender<Result<World>>,
        config: w::Config,
    },

    List {
        #[derivative(Debug = "ignore")]
        tx: oneshot::Sender<Vec<World>>,
    },

    Release {
        id: WorldId,
    },
}
