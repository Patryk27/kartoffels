use crate::{UserId, UserName};
use jiff::Timestamp;
use tokio::sync::oneshot;

#[derive(Debug)]
pub struct SessionEntry {
    user: Option<(UserId, UserName)>,
    upload: Option<oneshot::Sender<Vec<u8>>>,
    created_at: Timestamp,
}

impl SessionEntry {
    pub fn new(user: Option<(UserId, UserName)>) -> Self {
        Self {
            user,
            upload: None,
            created_at: Timestamp::now(),
        }
    }

    pub fn user_id(&self) -> Option<UserId> {
        Some(self.user.as_ref()?.0)
    }

    pub fn user_name(&self) -> Option<&UserName> {
        Some(&self.user.as_ref()?.1)
    }

    pub fn created_at(&self) -> Timestamp {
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
