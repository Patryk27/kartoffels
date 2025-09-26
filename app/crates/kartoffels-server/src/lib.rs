#![feature(map_try_insert)]
#![feature(try_blocks)]

mod config;
mod system;
mod ui;

pub mod admin;
pub mod http;
pub mod ssh;

pub(crate) use self::config::*;
pub use self::system::*;
use anyhow::Result;
use clap::Parser;
use indoc::indoc;
use russh::keys::PrivateKey;
use std::env;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::time::Duration;
use tokio::net::TcpListener;
use tokio::{select, signal, time, try_join};
use tokio_util::sync::CancellationToken;
use tracing::{error, info, warn};
use tracing_subscriber::fmt;

const LOGO: &str = indoc! {r#"
     _              _         __  __     _
    | |            | |       / _|/ _|   | |
    | | ____ _ _ __| |_ ___ | |_| |_ ___| |___
    | |/ / _` | '__| __/ _ \|  _|  _/ _ \ / __|
    |   < (_| | |  | || (_) | | | ||  __/ \__ \
    |_|\_\__,_|_|   \__\___/|_| |_| \___|_|___/
"#};

#[derive(Debug, Parser)]
pub struct Cmd {
    store: PathBuf,

    #[clap(long)]
    admin: Option<SocketAddr>,

    #[clap(long)]
    http: Option<SocketAddr>,

    #[clap(long)]
    ssh: Option<SocketAddr>,

    #[clap(long)]
    debug: bool,

    #[clap(long)]
    log_time: bool,
}

impl Cmd {
    pub fn run(self) -> Result<()> {
        self.init_tracing();
        self.print_logo();

        tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()?
            .block_on(self.start())
    }

    fn init_tracing(&self) {
        let filter = env::var("RUST_LOG").unwrap_or_else(|_| {
            if self.debug {
                "tower=debug,kartoffels=debug".into()
            } else {
                "kartoffels=info".into()
            }
        });

        if self.debug {
            warn!("--debug is active");
        }

        if self.log_time {
            tracing_subscriber::fmt()
                .event_format(fmt::format::Format::default())
                .with_env_filter(filter)
                .init();
        } else {
            tracing_subscriber::fmt()
                .event_format(fmt::format::Format::default().without_time())
                .with_env_filter(filter)
                .init();
        }
    }

    fn print_logo(&self) {
        for line in LOGO.lines() {
            info!("{}", line);
        }

        info!("");
    }

    async fn start(self) -> Result<()> {
        info!("starting");

        ui::init();

        let system = System::new(Some(&self.store)).await?;
        let shutdown = CancellationToken::new();

        let key = system
            .config
            .get_or_insert(ServerPrivateKey::new)
            .await?
            .parse()?;

        let result = {
            let admin = self.admin(&system, &shutdown, &key);
            let http = self.http(&system, &shutdown);
            let ssh = self.ssh(&system, &shutdown, &key);
            let watchdog = self.watchdog(&system, &shutdown);
            let terminate = self.terminate(&shutdown);

            try_join!(admin, http, ssh, watchdog, terminate)
        };

        match result {
            Ok(_) => {
                info!("shut down, goodbye");

                Ok(())
            }

            Err(err) => {
                error!("whoopsie, shutting down");

                // TODO shut down system

                Err(err)
            }
        }
    }

    async fn admin(
        &self,
        system: &System,
        shutdown: &CancellationToken,
        key: &PrivateKey,
    ) -> Result<()> {
        let Some(addr) = self.admin else {
            return Ok(());
        };

        let socket = TcpListener::bind(addr).await?;

        admin::start(socket, system.clone(), shutdown.clone(), key.clone())
            .await
    }

    async fn http(
        &self,
        system: &System,
        shutdown: &CancellationToken,
    ) -> Result<()> {
        let Some(addr) = self.http else {
            return Ok(());
        };

        let socket = TcpListener::bind(addr).await?;

        http::start(socket, system.clone(), shutdown.clone()).await
    }

    async fn ssh(
        &self,
        system: &System,
        shutdown: &CancellationToken,
        key: &PrivateKey,
    ) -> Result<()> {
        let Some(addr) = self.ssh else {
            return Ok(());
        };

        let socket = TcpListener::bind(addr).await?;

        ssh::start(socket, system.clone(), shutdown.clone(), key.clone()).await
    }

    async fn watchdog(
        &self,
        system: &System,
        shutdown: &CancellationToken,
    ) -> Result<()> {
        let watchdog = async {
            time::sleep(Duration::from_secs(1)).await;
            time::timeout(Duration::from_secs(1), system.ping()).await??;

            // ---

            loop {
                let result =
                    time::timeout(Duration::from_secs(1), system.ping()).await;

                match result {
                    Ok(Ok(_)) => {
                        //
                    }
                    Ok(Err(err)) => {
                        error!(?err, "ping failed");
                    }
                    Err(err) => {
                        error!(?err, "ping failed");
                    }
                }

                time::sleep(Duration::from_secs(10)).await;
            }
        };

        shutdown
            .run_until_cancelled(watchdog)
            .await
            .unwrap_or(Ok(()))
    }

    async fn terminate(&self, shutdown: &CancellationToken) -> Result<()> {
        let ctrl_c = async {
            signal::ctrl_c()
                .await
                .expect("failed to install C-c handler");

            info!("got the C-c signal, shutting down");
        };

        #[cfg(unix)]
        let terminate = async {
            signal::unix::signal(signal::unix::SignalKind::terminate())
                .expect("failed to install signal handler")
                .recv()
                .await;

            info!("got the termination signal, shutting down");
        };

        #[cfg(not(unix))]
        let terminate = std::future::pending::<()>();

        select! {
            _ = ctrl_c => {},
            _ = terminate => {},
        };

        shutdown.cancel();

        Ok(())
    }
}
