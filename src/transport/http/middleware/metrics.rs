use std::time::{Duration, Instant};

pub struct MetricsService;
use axum::{extract::Request, middleware::Next, response::Response};

impl MetricsService {
    fn start_timer() -> Instant {
        Instant::now()
    }

    fn record_request(method: &str, path: &str, status: u16, latency: Duration) {
        tracing::info!(
            method = method,
            path = path,
            status = status,
            latency_ms = latency.as_millis(),
            "request completed"
        );
    }

    pub async fn track_request(req: Request, next: Next) -> Response {
        let method = req.method().to_string();
        let path = req.uri().path().to_string();

        let start = Self::start_timer();

        let response = next.run(req).await;

        Self::record_request(&method, &path, response.status().as_u16(), start.elapsed());

        response
    }
}
