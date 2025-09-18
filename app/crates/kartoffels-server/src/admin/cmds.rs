mod session;

use self::session::*;
use crate::System;
use anyhow::Result;
use clap::Parser;
use russh::server::Session;
use russh::{ChannelId, CryptoVec};
use std::fmt;

#[derive(Debug, Parser)]
pub enum Cmd {
    #[command(subcommand)]
    Session(SessionCmd),
    // TODO user setrole cmd
}

impl Cmd {
    pub async fn run(self, ctxt: &mut CmdContext<'_>) -> Result<()> {
        match self {
            Self::Session(cmd) => cmd.run(ctxt).await,
        }
    }
}

#[derive(Debug)]
pub struct CmdContext<'a> {
    pub system: &'a System,
    pub channel: ChannelId,
    pub session: &'a mut Session,
}

impl fmt::Write for CmdContext<'_> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.session
            .data(self.channel, CryptoVec::from(s.as_bytes()))
            .map_err(|_| fmt::Error)
    }
}
