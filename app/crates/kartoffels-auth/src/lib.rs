mod session;
mod sessions;
mod user;
mod users;

pub use self::session::*;
use self::sessions::*;
pub use self::user::*;
use self::users::*;
use anyhow::{Context, Result};
use kartoffels_database::Database;
use std::fmt::Debug;
use std::sync::Arc;
use tokio::sync::Mutex;
use tracing::{info, instrument};

#[derive(Clone, Debug)]
pub struct Auth {
    state: Arc<Mutex<State>>,
}

impl Auth {
    pub fn new(db: Database) -> Self {
        Self {
            state: Arc::new(Mutex::new(State {
                users: Users::new(db),
                sessions: Default::default(),
            })),
        }
    }

    #[instrument(skip(self, key))]
    pub async fn sign_in(
        &self,
        key: Option<&UserPublicKey>,
    ) -> Result<Session> {
        info!("signing-in");

        let mut state = self.state.lock().await;

        let user = if let Some(key) = key {
            Some(state.users.get_or_insert(key).await?)
        } else {
            None
        };

        if let Some((id, _)) = &user {
            state.users.touch(*id).await?;
        }

        Ok(state.sessions.create(user, Arc::downgrade(&self.state)))
    }

    #[cfg(any(test, feature = "utils"))]
    pub async fn sign_in_random(&self) -> Session {
        self.sign_in(Some(&UserPublicKey::random())).await.unwrap()
    }

    #[instrument(skip(self))]
    pub async fn session(&self, id: SessionId) -> Result<Session> {
        self.sessions(id)
            .await
            .into_iter()
            .next()
            .with_context(|| format!("couldn't find session `{id}`"))
    }

    #[instrument(skip(self))]
    pub async fn sessions(
        &self,
        id: impl Into<Option<SessionId>> + Debug,
    ) -> Vec<Session> {
        self.state.lock().await.sessions.find(id.into())
    }
}

#[derive(Debug)]
struct State {
    users: Users,
    sessions: Sessions,
}
