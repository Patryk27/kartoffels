mod client;
mod cmds;
mod server;

use self::client::*;
use self::cmds::*;
use self::server::*;
use anyhow::Result;
use itertools::Either;
use kartoffels_store::Store;
use russh::SshId;
use russh::keys::PrivateKey;
use russh::server::{Config, Server};
use std::sync::Arc;
use std::time::Duration;
use tokio::net::TcpListener;
use tokio::select;
use tokio_util::sync::CancellationToken;
use tracing::info;

pub async fn start(
    socket: TcpListener,
    store: Arc<Store>,
    shutdown: CancellationToken,
    key: PrivateKey,
) -> Result<()> {
    info!(addr = ?socket.local_addr()?, "starting");

    let config = Arc::new(Config {
        server_id: SshId::Standard(format!(
            "SSH-2.0-kartoffels_{}",
            env!("CARGO_PKG_VERSION")
        )),
        inactivity_timeout: Some(Duration::from_secs(60)),
        auth_rejection_time: Duration::from_secs(3),
        auth_rejection_time_initial: Some(Duration::from_secs(0)),
        keys: vec![key],
        nodelay: true,
        ..Default::default()
    });

    info!("ready");

    let mut server = AppServer::new(store);
    let server = server.run_on_socket(config, &socket);
    let shutdown = shutdown.cancelled();

    let result = select! {
        result = server => Either::Left(result),
        _ = shutdown => Either::Right(()),
    };

    match result {
        Either::Left(result) => Ok(result?),

        Either::Right(_) => {
            info!("shutting down");
            Ok(())
        }
    }
}
