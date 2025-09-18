mod list;

pub use self::list::*;
use super::CmdContext;
use anyhow::Result;
use clap::Parser;

#[derive(Debug, Parser)]
pub enum SessionCmd {
    List(ListSessionsCmd),
}

impl SessionCmd {
    pub async fn run(self, ctxt: &mut CmdContext<'_>) -> Result<()> {
        match self {
            Self::List(cmd) => cmd.run(ctxt).await,
        }
    }
}
