use super::CmdContext;
use anyhow::Result;
use clap::Parser;
use prettytable::{Table, row};
use std::fmt::Write;

#[derive(Debug, Parser)]
pub struct ListSessionsCmd;

impl ListSessionsCmd {
    pub async fn run(self, ctxt: &mut CmdContext<'_>) -> Result<()> {
        let mut table = Table::new();

        table.add_row(row!["id", "user-id", "user-role", "created-at"]);

        for session in ctxt.system.auth.find_sessions(None).await? {
            let id = session.id();

            session.with(|sess| {
                table.add_row(row![
                    id,
                    sess.user_id()
                        .map(|id| id.to_string())
                        .unwrap_or_else(|| "-".into()),
                    sess.user_role(),
                    sess.created_at()
                ]);
            });
        }

        writeln!(ctxt, "{table}")?;

        Ok(())
    }
}
