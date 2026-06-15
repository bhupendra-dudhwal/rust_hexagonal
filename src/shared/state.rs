use std::sync::Arc;

use anyhow::{Result, anyhow};

use crate::{
    application::services::ApplicationServices,
    infrastructure::config::{loader::RuntimeConfig, settings::Settings},
};

#[derive(Clone)]
pub struct AppState {
    settings: Arc<Settings>,
    runtime_config: Arc<RuntimeConfig>,
    services: ApplicationServices,
}

impl AppState {
    pub fn builder() -> AppStateBuilder {
        AppStateBuilder::default()
    }

    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    pub fn services(&self) -> &ApplicationServices {
        &self.services
    }

    pub fn runtime_config(&self) -> &RuntimeConfig {
        &self.runtime_config
    }
}

#[derive(Default)]
pub struct AppStateBuilder {
    settings: Option<Arc<Settings>>,
    runtime_config: Option<Arc<RuntimeConfig>>,
    services: Option<ApplicationServices>,
}

impl AppStateBuilder {
    pub fn settings(mut self, settings: Arc<Settings>) -> Self {
        self.settings = Some(settings);
        self
    }

    pub fn runtime_config(mut self, runtime_config: Arc<RuntimeConfig>) -> Self {
        self.runtime_config = Some(runtime_config);
        self
    }

    pub fn services(mut self, services: ApplicationServices) -> Self {
        self.services = Some(services);
        self
    }

    pub fn build(self) -> Result<AppState> {
        Ok(AppState {
            settings: self
                .settings
                .ok_or_else(|| anyhow!("application settings are required"))?,
            services: self
                .services
                .ok_or_else(|| anyhow!("application services are required"))?,
            runtime_config: self
                .runtime_config
                .ok_or_else(|| anyhow!("runtime config are required"))?,
        })
    }
}
