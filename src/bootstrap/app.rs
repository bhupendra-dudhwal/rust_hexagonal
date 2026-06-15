use crate::{runtime::http_server::HttpServer, shared::state::AppState};
use anyhow::Result;

pub struct App {
    pub http_server: HttpServer,
    pub state: AppState,
}

impl App {
    pub async fn run(self) -> Result<()> {
        self.http_server.run().await
    }
}
