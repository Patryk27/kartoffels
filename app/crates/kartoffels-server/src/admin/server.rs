use super::AppClient;
use crate::System;
use russh::server::Server;
use std::net::SocketAddr;

#[derive(Debug)]
pub struct AppServer {
    system: System,
}

impl AppServer {
    pub fn new(system: System) -> Self {
        Self { system }
    }
}

impl Server for AppServer {
    type Handler = AppClient;

    fn new_client(&mut self, addr: Option<SocketAddr>) -> AppClient {
        let addr = addr
            .map(|addr| addr.to_string())
            .unwrap_or_else(|| "-".into());

        AppClient::new(self.system.clone(), addr)
    }
}
