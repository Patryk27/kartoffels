mod entry;
mod id;

pub use self::entry::*;
pub use self::id::*;
use crate::{UserId, UserName};
use anyhow::{Context, Result};
use derivative::Derivative;
use parking_lot::Mutex;
use std::sync::Arc;

#[derive(Clone, Derivative)]
#[derivative(Debug)]
pub struct Session {
    id: SessionId,
    entry: Arc<Mutex<SessionEntry>>,

    #[allow(clippy::type_complexity)]
    #[derivative(Debug = "ignore")]
    on_drop: Option<Arc<Box<dyn FnOnce(SessionId) + Send + Sync>>>,
}

impl Session {
    pub(crate) fn new(id: SessionId, entry: Arc<Mutex<SessionEntry>>) -> Self {
        Self {
            id,
            entry,
            on_drop: None,
        }
    }

    pub fn id(&self) -> SessionId {
        self.id
    }

    pub fn user_id(&self) -> Option<UserId> {
        self.with(|this| this.user_id())
    }

    pub fn user_id_or_err(&self) -> Result<UserId> {
        self.user_id()
            .context("you must be signed in to perform this action")
    }

    pub fn user_name(&self) -> Option<UserName> {
        self.with(|this| this.user_name().cloned())
    }

    pub fn with<T>(&self, f: impl FnOnce(&mut SessionEntry) -> T) -> T {
        f(&mut self.entry.lock())
    }

    pub(crate) fn on_drop(
        mut self,
        f: impl FnOnce(SessionId) + Send + Sync + 'static,
    ) -> Self {
        self.on_drop = Some(Arc::new(Box::new(f)));
        self
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        if let Some(f) = self.on_drop.take()
            && let Some(f) = Arc::into_inner(f)
        {
            f(self.id);
        }
    }
}
