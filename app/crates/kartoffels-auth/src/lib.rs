mod session;
mod sessions;
mod user;
mod users;

pub use self::session::*;
use self::sessions::*;
pub use self::user::*;
use self::users::*;
use anyhow::{Context, Result, anyhow};
use derivative::Derivative;
use kartoffels_database::Database;
use std::fmt::Debug;
use tokio::sync::{mpsc, oneshot};
use tokio::task;
use tracing::{Instrument, Span, debug, error, info, instrument};

#[derive(Clone, Debug)]
pub struct Auth {
    tx: mpsc::Sender<(Span, Request)>,
}

impl Auth {
    const ERR: &str = "auth has crashed";

    pub fn new(db: Database) -> Self {
        let (tx, rx) = mpsc::channel(128);

        let this = Actor {
            users: Users::new(db),
            sessions: Sessions::new(tx.downgrade()),
        };

        task::spawn(async move {
            if let Err(err) = this.main(rx).await {
                error!(?err, "auth crashed");
            }
        });

        Self { tx }
    }

    #[instrument(skip(self))]
    pub async fn login(&self, key: Option<UserPublicKey>) -> Result<Session> {
        self.send(|tx| Request::Login { tx, key }).await?
    }

    #[instrument(skip(self))]
    pub async fn get_session(&self, id: SessionId) -> Result<Session> {
        self.find_sessions(id)
            .await?
            .into_iter()
            .next()
            .with_context(|| format!("couldn't find session `{id}`"))
    }

    #[instrument(skip(self))]
    pub async fn find_sessions(
        &self,
        id: impl Into<Option<SessionId>> + Debug,
    ) -> Result<Vec<Session>> {
        self.send(|tx| Request::FindSessions { tx, id: id.into() })
            .await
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
    users: Users,
    sessions: Sessions,
}

impl Actor {
    async fn main(
        mut self,
        mut rx: mpsc::Receiver<(Span, Request)>,
    ) -> Result<()> {
        loop {
            let (span, request) = rx.recv().await.context(Auth::ERR)?;

            async {
                match request {
                    Request::Login { tx, key } => {
                        _ = tx.send(self.login(key).await);
                    }
                    Request::FindSessions { tx, id } => {
                        _ = tx.send(self.find_sessions(id));
                    }
                    Request::ReleaseSession { id } => {
                        self.release_session(id);
                    }
                }
            }
            .instrument(span)
            .await;
        }
    }

    async fn login(&mut self, key: Option<UserPublicKey>) -> Result<Session> {
        info!(?key, "logging-in");

        let user = if let Some(key) = key {
            Some(self.users.get_or_insert(&key)?)
        } else {
            None
        };

        if let Some((id, _)) = user {
            self.users.touch(id)?;
        }

        Ok(self.sessions.create(user))
    }

    fn find_sessions(&self, id: Option<SessionId>) -> Vec<Session> {
        self.sessions.find(id)
    }

    fn release_session(&mut self, id: SessionId) {
        debug!(?id, "session released");

        self.sessions.remove(id);
    }
}

#[derive(Derivative)]
#[derivative(Debug)]
enum Request {
    Login {
        #[derivative(Debug = "ignore")]
        tx: oneshot::Sender<Result<Session>>,
        key: Option<UserPublicKey>,
    },

    FindSessions {
        #[derivative(Debug = "ignore")]
        tx: oneshot::Sender<Vec<Session>>,
        id: Option<SessionId>,
    },

    ReleaseSession {
        id: SessionId,
    },
}
