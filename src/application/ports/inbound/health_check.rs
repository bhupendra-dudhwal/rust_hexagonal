use async_trait::async_trait;

use crate::application::queries::HealthView;

#[async_trait]
pub trait HealthCheckUseCase: Send + Sync {
    async fn readiness(&self) -> HealthView;

    async fn liveness(&self) -> HealthView;
}
