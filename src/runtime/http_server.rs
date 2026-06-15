use anyhow::{Result, anyhow};
use axum::Router;
use std::net::SocketAddr;
use tokio::net::TcpListener;

use crate::bootstrap::shutdown::shutdown_signal;

pub struct HttpServer {
    addr: SocketAddr,
    router: Router,
}

impl HttpServer {
    pub fn builder() -> HttpServerBuilder {
        HttpServerBuilder::default()
    }

    pub fn new(addr: SocketAddr, router: Router) -> Self {
        Self { addr, router }
    }

    pub async fn run(self) -> Result<()> {
        let listener = TcpListener::bind(self.addr).await?;

        tracing::info! {"http server listening on {}", self.addr};

        axum::serve(listener, self.router)
            .with_graceful_shutdown(shutdown_signal())
            .await?;

        Ok(())
    }
}

#[derive(Default)]
pub struct HttpServerBuilder {
    addr: Option<SocketAddr>,
    router: Option<Router>,
}

impl HttpServerBuilder {
    pub fn addr(mut self, addr: SocketAddr) -> Self {
        self.addr = Some(addr);
        self
    }

    pub fn router(mut self, router: Router) -> Self {
        self.router = Some(router);
        self
    }

    pub fn build(self) -> Result<HttpServer> {
        Ok(HttpServer {
            addr: self
                .addr
                .ok_or_else(|| anyhow!("HTTP server address is required"))?,
            router: self
                .router
                .ok_or_else(|| anyhow!("HTTP server router is required"))?,
        })
    }
}
