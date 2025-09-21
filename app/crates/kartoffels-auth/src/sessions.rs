use crate::{Session, SessionEntry, SessionId, State, UserId, UserRole};
use parking_lot::Mutex;
use std::collections::{HashMap, hash_map};
use std::sync::{Arc, Weak};
use tokio::sync::Mutex as TokioMutex;
use tokio::task;
use tracing::{debug, info};

#[derive(Debug, Default)]
pub struct Sessions {
    entries: HashMap<SessionId, Arc<Mutex<SessionEntry>>>,
}

impl Sessions {
    pub fn create(
        &mut self,
        user: Option<(UserId, UserRole)>,
        state: Weak<TokioMutex<State>>,
    ) -> Session {
        let (id, entry) = {
            loop {
                let id = SessionId::new(rand::random());

                if let hash_map::Entry::Vacant(entry) = self.entries.entry(id) {
                    info!(?id, "session created");

                    let entry = entry
                        .insert(Arc::new(Mutex::new(SessionEntry::new(user))))
                        .clone();

                    break (id, entry);
                }
            }
        };

        Session::new(id, entry).on_drop({
            move |id| {
                if let Some(state) = state.upgrade() {
                    task::spawn(async move {
                        state.lock().await.sessions.remove(id);

                        debug!(?id, "session destroyed");
                    });
                }
            }
        })
    }

    pub fn find(&self, id: Option<SessionId>) -> Vec<Session> {
        if let Some(id) = id {
            self.entries
                .get(&id)
                .into_iter()
                .map(|entry| Session::new(id, entry.clone()))
                .collect()
        } else {
            self.entries
                .iter()
                .map(|(id, entry)| Session::new(*id, entry.clone()))
                .collect()
        }
    }

    pub fn remove(&mut self, id: SessionId) {
        self.entries.remove(&id);
    }
}
