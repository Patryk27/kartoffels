use crate::{Request, Session, SessionEntry, SessionId, UserId, UserRole};
use parking_lot::Mutex;
use std::collections::{HashMap, hash_map};
use std::sync::Arc;
use tokio::sync::mpsc;
use tokio::task;
use tracing::{Span, info};

#[derive(Debug)]
pub struct Sessions {
    tx: mpsc::WeakSender<(Span, Request)>,
    entries: HashMap<SessionId, Arc<Mutex<SessionEntry>>>,
}

impl Sessions {
    pub fn new(tx: mpsc::WeakSender<(Span, Request)>) -> Self {
        Self {
            tx,
            entries: Default::default(),
        }
    }

    pub fn create(&mut self, user: Option<(UserId, UserRole)>) -> Session {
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
            let tx = self.tx.clone();

            move |id| {
                if let Some(tx) = tx.upgrade() {
                    task::spawn(async move {
                        _ = tx
                            .send((
                                Span::none(),
                                Request::ReleaseSession { id },
                            ))
                            .await;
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
