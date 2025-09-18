use crate::{UserId, UserRole};
use chrono::{DateTime, Utc};
use tokio::sync::oneshot;

#[derive(Debug)]
pub struct SessionEntry {
    user: Option<(UserId, UserRole)>,
    upload: Option<oneshot::Sender<Vec<u8>>>,
    created_at: DateTime<Utc>,
}

impl SessionEntry {
    pub fn new(user: Option<(UserId, UserRole)>) -> Self {
        Self {
            user,
            upload: None,
            created_at: Utc::now(),
        }
    }

    pub fn user_id(&self) -> Option<UserId> {
        Some(self.user?.0)
    }

    pub fn user_role(&self) -> UserRole {
        self.user.map(|(_, role)| role).unwrap_or_default()
    }

    pub fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }

    pub fn request_upload(&mut self) -> SessionUploadInterest {
        let (tx, rx) = oneshot::channel();

        self.upload = Some(tx);

        SessionUploadInterest { rx }
    }

    #[allow(clippy::result_unit_err)]
    pub fn complete_upload(&mut self, src: Vec<u8>) -> Result<(), ()> {
        if let Some(tx) = self.upload.take() {
            _ = tx.send(src);

            Ok(())
        } else {
            Err(())
        }
    }
}

#[derive(Debug)]
pub struct SessionUploadInterest {
    rx: oneshot::Receiver<Vec<u8>>,
}

impl SessionUploadInterest {
    pub fn try_recv(&mut self) -> Option<Vec<u8>> {
        self.rx.try_recv().ok()
    }
}
