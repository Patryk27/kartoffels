use crate::{Session, SessionEntry, SessionId, UserId};
use kartoffels_utils::Id;
use parking_lot::Mutex;
use std::collections::{HashMap, hash_map};
use std::sync::Arc;
use tokio::sync::mpsc;
use tracing::info;

#[derive(Debug)]
pub struct Sessions {
    entries: HashMap<SessionId, Arc<Mutex<SessionEntry>>>,
    abandoned: (mpsc::Sender<SessionId>, mpsc::Receiver<SessionId>),
    next_id: Option<u64>,
}

impl Sessions {
    pub fn new(testing: bool) -> Self {
        Self {
            entries: Default::default(),
            abandoned: mpsc::channel(32),
            next_id: testing.then_some(0),
        }
    }

    pub fn create(&mut self, user: Option<UserId>) -> Session {
        let (id, entry) = {
            loop {
                let id = SessionId::new(
                    self.next_id
                        .as_mut()
                        .map(|id| {
                            *id += 1;
                            Id::new(*id)
                        })
                        .unwrap_or_else(rand::random),
                );

                if let hash_map::Entry::Vacant(entry) = self.entries.entry(id) {
                    info!(?id, "session created");

                    let entry = entry
                        .insert(Arc::new(Mutex::new(SessionEntry::new(
                            self.next_id.is_some(),
                            user,
                        ))))
                        .clone();

                    break (id, entry);
                }
            }
        };

        Session::new(id, entry).on_abandoned(self.abandoned.0.clone())
    }

    pub fn find(&self, id: impl Into<Option<SessionId>>) -> Vec<Session> {
        if let Some(id) = id.into() {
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

    pub async fn gc(&mut self) {
        if let Some(id) = self.abandoned.1.recv().await
            && self.entries.remove(&id).is_some()
        {
            info!(?id, "session collected");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SessionRole;
    use kartoffels_utils::Id;

    fn id(id: u64) -> SessionId {
        SessionId::new(Id::new(id))
    }

    #[tokio::test]
    async fn smoke() {
        let mut target = Sessions::new(true);

        // ---

        let s1 = target.create(None);
        let s2 = target.create(None);
        let s3 = target.create(None);

        assert_eq!(id(1), s1.id());
        assert_eq!(id(2), s2.id());
        assert_eq!(id(3), s3.id());
        assert_eq!(3, target.find(None).len());

        // ---

        assert!(s1.with(|s| s.role().is_user()));
        assert!(s2.with(|s| s.role().is_user()));
        assert!(s3.with(|s| s.role().is_user()));

        target.find(Some(id(2)))[0].with(|s| {
            *s.role_mut() = SessionRole::Admin;
        });

        assert!(s1.with(|s| s.role().is_user()));
        assert!(s2.with(|s| s.role().is_admin()));
        assert!(s3.with(|s| s.role().is_user()));

        // ---

        drop(s1);
        target.gc().await;

        assert_eq!(2, target.find(None).len());
        assert!(target.find(id(1)).is_empty());
        assert!(!target.find(id(2)).is_empty());
        assert!(!target.find(id(3)).is_empty());

        // --

        drop(s3);
        target.gc().await;

        assert_eq!(1, target.find(None).len());
        assert!(target.find(id(1)).is_empty());
        assert!(!target.find(id(2)).is_empty());
        assert!(target.find(id(3)).is_empty());

        // --

        drop(s2);
        target.gc().await;

        assert!(target.find(None).is_empty());
        assert!(target.find(id(1)).is_empty());
        assert!(target.find(id(2)).is_empty());
        assert!(target.find(id(3)).is_empty());
    }
}
