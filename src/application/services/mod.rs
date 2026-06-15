use std::sync::Arc;

use anyhow::{Result, anyhow};

use crate::application::ports::inbound::{HealthCheckUseCase, RegisterUserUseCase};

pub mod health_service;
pub mod user_registration_service;

pub use health_service::HealthCheckService;
pub use user_registration_service::UserRegistrationService;

#[derive(Clone)]
pub struct ApplicationServices {
    health_check: Arc<dyn HealthCheckUseCase>,
    user_registration: Arc<dyn RegisterUserUseCase>,
}

impl ApplicationServices {
    pub fn builder() -> ApplicationServicesBuilder {
        ApplicationServicesBuilder::default()
    }

    pub fn health_check(&self) -> Arc<dyn HealthCheckUseCase> {
        Arc::clone(&self.health_check)
    }

    pub fn user_registration(&self) -> Arc<dyn RegisterUserUseCase> {
        Arc::clone(&self.user_registration)
    }
}

#[derive(Default)]
pub struct ApplicationServicesBuilder {
    health_check: Option<Arc<dyn HealthCheckUseCase>>,
    user_registration: Option<Arc<dyn RegisterUserUseCase>>,
}

impl ApplicationServicesBuilder {
    pub fn health_check(mut self, health_check: Arc<dyn HealthCheckUseCase>) -> Self {
        self.health_check = Some(health_check);
        self
    }

    pub fn user_registration(mut self, user_registration: Arc<dyn RegisterUserUseCase>) -> Self {
        self.user_registration = Some(user_registration);
        self
    }

    pub fn build(self) -> Result<ApplicationServices> {
        Ok(ApplicationServices {
            health_check: self
                .health_check
                .ok_or_else(|| anyhow!("health check service is required"))?,
            user_registration: self
                .user_registration
                .ok_or_else(|| anyhow!("user registration service is required"))?,
        })
    }
}
