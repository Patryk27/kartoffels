use super::AppClient;
use kartoffels_store::Store;
use russh::server::Server;
use std::net::SocketAddr;

#[derive(Debug)]
pub struct AppServer {
    store: Store,
}

impl AppServer {
    pub fn new(store: Store) -> Self {
        Self { store }
    }
}

impl Server for AppServer {
    type Handler = AppClient;

    fn new_client(&mut self, addr: Option<SocketAddr>) -> AppClient {
        let addr = addr
            .map(|addr| addr.to_string())
            .unwrap_or_else(|| "-".into());

        AppClient::new(self.store.clone(), addr)
    }
}
