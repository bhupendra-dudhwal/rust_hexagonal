use async_trait::async_trait;

use crate::{
    application::{ports::inbound::HealthCheckUseCase, queries::HealthView},
    domain::health::HealthSnapshot,
    shared::constants::APPLICATION_NAME,
};

#[derive(Debug, Clone)]
pub struct HealthCheckService {
    component_name: String,
}

impl HealthCheckService {
    pub fn builder() -> HealthCheckServiceBuilder {
        HealthCheckServiceBuilder::default()
    }
}

#[derive(Debug, Clone)]
pub struct HealthCheckServiceBuilder {
    component_name: String,
}

impl Default for HealthCheckServiceBuilder {
    fn default() -> Self {
        Self {
            component_name: APPLICATION_NAME.to_owned(),
        }
    }
}

impl HealthCheckServiceBuilder {
    pub fn component_name(mut self, component_name: impl Into<String>) -> Self {
        let component_name = component_name.into();

        if !component_name.trim().is_empty() {
            self.component_name = component_name;
        }

        self
    }

    pub fn build(self) -> HealthCheckService {
        HealthCheckService {
            component_name: self.component_name,
        }
    }
}

#[async_trait]
impl HealthCheckUseCase for HealthCheckService {
    async fn readiness(&self) -> HealthView {
        HealthSnapshot::serving(self.component_name.clone()).into()
    }

    async fn liveness(&self) -> HealthView {
        HealthSnapshot::serving(self.component_name.clone()).into()
    }
}
