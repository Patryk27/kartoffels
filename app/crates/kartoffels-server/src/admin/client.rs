use super::Cmd;
use super::cmds::CmdContext;
use crate::System;
use anyhow::{Context, Error, Result, anyhow};
use clap::Parser;
use kartoffels_auth::{Session as AuthSession, UserPublicKey};
use kartoffels_tui::ErrorExt;
use russh::keys::PublicKey;
use russh::server::{Auth, Handler, Msg, Session};
use russh::{Channel, ChannelId, CryptoVec, Pty};
use std::iter;
use tracing::{Span, info, info_span, warn};

#[derive(Debug)]
pub struct AppClient {
    system: System,
    session: Option<AuthSession>,
    span: Span,
}

impl AppClient {
    pub fn new(system: System, addr: String) -> Self {
        let span = info_span!("ssh", %addr);

        info!(parent: &span, "connection opened");

        Self {
            system,
            session: None,
            span,
        }
    }
}

impl Handler for AppClient {
    type Error = Error;

    async fn auth_none(&mut self, _: &str) -> Result<Auth> {
        warn!("rejecting none-auth");
        warn!("someone foreign just tried to login to admin panel");

        Ok(Auth::reject())
    }

    async fn auth_publickey(
        &mut self,
        _: &str,
        key: &PublicKey,
    ) -> Result<Auth> {
        let fingerprint = key.fingerprint(Default::default()).to_string();
        let key = UserPublicKey::new(key)?;
        let session = self.system.auth.sign_in(Some(&key), false).await?;

        if session.user_role().is_admin() {
            info!(?fingerprint, "accepting key-auth");

            self.session = Some(session);

            Ok(Auth::Accept)
        } else {
            warn!(?fingerprint, "rejecting key-auth");
            warn!(
                ?fingerprint,
                "someone foreign just tried to login to admin panel"
            );

            Ok(Auth::reject())
        }
    }

    async fn channel_open_session(
        &mut self,
        _: Channel<Msg>,
        _: &mut Session,
    ) -> Result<bool> {
        Ok(true)
    }

    async fn data(
        &mut self,
        _: ChannelId,
        _: &[u8],
        _: &mut Session,
    ) -> Result<()> {
        Err(anyhow!("unsupported operation"))
    }

    async fn extended_data(
        &mut self,
        _: ChannelId,
        _: u32,
        _: &[u8],
        _: &mut Session,
    ) -> Result<()> {
        Err(anyhow!("unsupported operation"))
    }

    async fn pty_request(
        &mut self,
        _: ChannelId,
        _: &str,
        _: u32,
        _: u32,
        _: u32,
        _: u32,
        _: &[(Pty, u32)],
        _: &mut Session,
    ) -> Result<()> {
        Err(anyhow!("unsupported operation"))
    }

    async fn exec_request(
        &mut self,
        channel: ChannelId,
        data: &[u8],
        session: &mut Session,
    ) -> Result<()> {
        if self.session.is_none() {
            return Err(anyhow!("unauthorized"));
        }

        let mut exit_code = 1;

        let result: Result<()> = try {
            let cmd = String::from_utf8(data.to_vec())?;

            info!(parent: &self.span, ?cmd, "executing");

            let cmd =
                shellwords::split(&cmd).context("couldn't parse command")?;

            let cmd = iter::once("kartoffels".into()).chain(cmd);

            let cmd = Cmd::try_parse_from(cmd).map_err(|err| {
                // Passthrough the error code so that we don't return code=1
                // when user just asks for `--help` etc.
                exit_code = err.exit_code();

                anyhow!("{}", err.to_string().to_lowercase())
            })?;

            cmd.run(&mut CmdContext {
                system: &self.system,
                channel,
                session,
            })
            .await?
        };

        match result {
            Ok(_) => {
                session.exit_status_request(channel, 0)?;
                session.close(channel)?;
            }

            Err(err) => {
                session.data(
                    channel,
                    CryptoVec::from(err.to_fmt_string().to_lowercase()),
                )?;

                session.exit_status_request(channel, exit_code as u32)?;
                session.close(channel)?;
            }
        }

        Ok(())
    }
}

impl Drop for AppClient {
    fn drop(&mut self) {
        info!(parent: &self.span, "connection closed");
    }
}
