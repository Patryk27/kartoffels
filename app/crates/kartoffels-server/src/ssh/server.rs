use super::AppClient;
use crate::System;
use russh::server::Server;
use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use tokio_util::sync::CancellationToken;

#[derive(Debug)]
pub struct AppServer {
    system: System,
    shutdown: CancellationToken,
    clients: Arc<AtomicUsize>,
}

impl AppServer {
    pub fn new(
        system: System,
        shutdown: CancellationToken,
        clients: Arc<AtomicUsize>,
    ) -> Self {
        Self {
            system,
            shutdown,
            clients,
        }
    }
}

impl Server for AppServer {
    type Handler = AppClient;

    fn new_client(&mut self, addr: Option<SocketAddr>) -> AppClient {
        let addr = addr
            .map(|addr| addr.to_string())
            .unwrap_or_else(|| "-".into());

        AppClient::new(
            self.system.clone(),
            self.shutdown.clone(),
            self.clients.clone(),
            addr,
        )
    }
}
