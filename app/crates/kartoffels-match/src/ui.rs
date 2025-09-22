use crate::Match;
use anyhow::Result;
use futures::future::BoxFuture;
use kartoffels_auth::Session;
use kartoffels_board::ViewCtrl;
use kartoffels_config::Config;
use kartoffels_tui::{Frame, Msg};
use std::future::pending;
use std::sync::LazyLock;
use tracing::debug;

static MSG: LazyLock<Msg> =
    LazyLock::new(|| Msg::new("Hello, World!").line("yass").build());

pub async fn run(
    config: &Config,
    session: &Session,
    frame: &mut Frame,
    mat: Match,
) -> Result<()> {
    debug!(id=?mat.id(), "run()");

    kartoffels_board::run(config, session, frame, |view| main(mat, view))
        .await?;

    Ok(())
}

fn main(_mat: Match, view: ViewCtrl) -> BoxFuture<'static, Result<()>> {
    Box::pin(async move {
        view.msg(&MSG).await?;

        pending().await
    })
}
