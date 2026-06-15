use axum::{
    extract::State,
    response::{IntoResponse, Response},
};

use crate::{
    application::queries::HealthView,
    shared::{
        api::{ApiPayload, ApiResponse},
        state::AppState,
        xml::Xml,
    },
};

pub struct HealthHttpHandler;

impl HealthHttpHandler {
    pub async fn readiness(State(state): State<AppState>) -> Response {
        let health_check = state.services().health_check();
        let view = health_check.readiness().await;

        Xml(ApiResponse::success(
            "health check completed",
            health_payload(view),
        ))
        .into_response()
    }

    pub async fn liveness(State(state): State<AppState>) -> Response {
        let health_check = state.services().health_check();
        let view = health_check.liveness().await;

        Xml(ApiResponse::success(
            "health check completed",
            health_payload(view),
        ))
        .into_response()
    }
}

fn health_payload(view: HealthView) -> ApiPayload {
    ApiPayload::new()
        .with_component(view.component())
        .with_status(view.status())
}
