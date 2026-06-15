use anyhow::{Result, anyhow};
use axum::{
    Router, middleware,
    routing::{get, post},
};
use tower_http::catch_panic::CatchPanicLayer;

use super::{
    handlers::{health_handler::HealthHttpHandler, user_handler::UserHttpHandler},
    middleware::metrics::MetricsService,
};

use crate::shared::state::AppState;

#[derive(Default)]
pub struct HttpRouterBuilder {
    state: Option<AppState>,
}

impl HttpRouterBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn state(mut self, state: AppState) -> Self {
        self.state = Some(state);
        self
    }

    pub fn build(self) -> Result<Router> {
        let state = self
            .state
            .ok_or_else(|| anyhow!("HTTP router state is required"))?;

        Ok(Router::new()
            .nest(
                "/healthz",
                Router::new()
                    .route("/readiness", get(HealthHttpHandler::readiness))
                    .route("/liveness", get(HealthHttpHandler::liveness)),
            )
            .route("/users", post(UserHttpHandler::register))
            .layer(middleware::from_fn(MetricsService::track_request))
            .layer(CatchPanicLayer::new())
            .with_state(state))
    }
}
