use super::AppChannel;
use crate::System;
use anyhow::{Context, Error, Result, anyhow};
use glam::uvec2;
use russh::keys::PublicKey;
use russh::server::{Auth, Handler, Msg, Response, Session};
use russh::{Channel, ChannelId, MethodKind, MethodSet, Pty};
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use tokio_util::sync::CancellationToken;
use tracing::{Span, debug, info, info_span};

#[derive(Debug)]
pub struct AppClient {
    system: System,
    shutdown: CancellationToken,
    clients: Arc<AtomicUsize>,
    key: Option<PublicKey>,
    channels: HashMap<ChannelId, AppChannel>,
    span: Span,
}

impl AppClient {
    pub fn new(
        system: System,
        shutdown: CancellationToken,
        clients: Arc<AtomicUsize>,
        addr: String,
    ) -> Self {
        let span = info_span!("ssh", %addr);

        info!(parent: &span, "connection opened");

        clients.fetch_add(1, Ordering::SeqCst);

        Self {
            span,
            system,
            clients,
            key: None,
            shutdown,
            channels: Default::default(),
        }
    }

    fn channel_mut(&mut self, id: ChannelId) -> Result<&mut AppChannel> {
        self.channels
            .get_mut(&id)
            .with_context(|| format!("unknown channel: {id}"))
    }
}

impl Handler for AppClient {
    type Error = Error;

    async fn auth_none(&mut self, user: &str) -> Result<Auth> {
        debug!(parent: &self.span, ?user, "auth_none()");

        Ok(Auth::Reject {
            proceed_with_methods: Some(MethodSet::from(
                vec![MethodKind::KeyboardInteractive, MethodKind::PublicKey]
                    .as_slice(),
            )),
            partial_success: false,
        })
    }

    async fn auth_publickey(
        &mut self,
        user: &str,
        key: &PublicKey,
    ) -> Result<Auth> {
        debug!(parent: &self.span, ?user, "auth_publickey()");

        let fingerprint = key.fingerprint(Default::default()).to_string();

        info!(?fingerprint, "accepting key-auth");

        self.key = Some(key.to_owned());

        Ok(Auth::Accept)
    }

    async fn auth_keyboard_interactive<'a>(
        &'a mut self,
        user: &str,
        _: &str,
        _: Option<Response<'a>>,
    ) -> Result<Auth> {
        debug!(parent: &self.span, ?user, "auth_keyboard_interactive()");

        Ok(Auth::Accept)
    }

    async fn channel_open_session(
        &mut self,
        channel: Channel<Msg>,
        _: &mut Session,
    ) -> Result<bool> {
        let app_channel = AppChannel::new(
            channel.id(),
            self.system.clone(),
            self.shutdown.clone(),
            self.key.clone(),
            &self.span,
        );

        let created =
            self.channels.try_insert(channel.id(), app_channel).is_ok();

        if created {
            Ok(true)
        } else {
            Err(anyhow!(
                "channel `{}` has been already opened",
                channel.id()
            ))
        }
    }

    async fn channel_close(
        &mut self,
        channel: ChannelId,
        _: &mut Session,
    ) -> Result<()> {
        if self.channels.remove(&channel).is_some() {
            Ok(())
        } else {
            Err(anyhow!("channel `{}` has been already closed", channel))
        }
    }

    async fn data(
        &mut self,
        id: ChannelId,
        data: &[u8],
        _: &mut Session,
    ) -> Result<()> {
        self.channel_mut(id)?.data(data).await?;

        Ok(())
    }

    async fn pty_request(
        &mut self,
        id: ChannelId,
        _: &str,
        width: u32,
        height: u32,
        _: u32,
        _: u32,
        _: &[(Pty, u32)],
        session: &mut Session,
    ) -> Result<()> {
        self.channel_mut(id)?
            .pty_request(id, uvec2(width, height), session)
            .await?;

        Ok(())
    }

    async fn window_change_request(
        &mut self,
        id: ChannelId,
        width: u32,
        height: u32,
        _: u32,
        _: u32,
        _: &mut Session,
    ) -> Result<()> {
        self.channel_mut(id)?
            .window_change_request(uvec2(width, height))
            .await?;

        Ok(())
    }
}

impl Drop for AppClient {
    fn drop(&mut self) {
        info!(parent: &self.span, "connection closed");

        self.clients.fetch_sub(1, Ordering::SeqCst);
    }
}
