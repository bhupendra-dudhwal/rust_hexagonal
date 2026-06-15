use std::{net::SocketAddr, sync::Arc};

use anyhow::Result;

use crate::{
    application::{
        ports::{
            inbound::{HealthCheckUseCase, RegisterUserUseCase},
            outbound::UserRepository,
        },
        services::{ApplicationServices, HealthCheckService, UserRegistrationService},
    },
    bootstrap::app::App,
    infrastructure::{
        config::{
            loader::{ConfigLoader, RuntimeConfig},
            settings::Settings,
        },
        observability::tracing,
        repositories::InMemoryUserRepository,
    },
    runtime::http_server::HttpServer,
    shared::state::AppState,
    transport::http::router::HttpRouterBuilder,
};

#[derive(Default)]
pub struct AppBuilder {
    settings: Option<Settings>,
}

impl AppBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn settings(mut self, settings: Settings) -> Self {
        self.settings = Some(settings);
        self
    }

    pub async fn build(self) -> Result<App> {
        let Self { settings } = self;
        let settings: Arc<Settings> = Arc::new(match settings {
            Some(settings) => settings,
            None => ConfigLoader::load()?,
        });

        let runtime_config = Arc::new(RuntimeConfig::new(
            settings.observability.prometheus_enabled,
        ));

        tracing::init(&settings.logging.level);

        let services = Self::build_services()?;
        let state = AppState::builder()
            .settings(Arc::clone(&settings))
            .runtime_config(Arc::clone(&runtime_config))
            .services(services)
            .build()?;
        let router = HttpRouterBuilder::new().state(state.clone()).build()?;

        let http_server = HttpServer::builder()
            .addr(Self::server_addr(&settings)?)
            .router(router)
            .build()?;

        Ok(App { state, http_server })
    }

    fn build_services() -> Result<ApplicationServices> {
        let user_repository: Arc<dyn UserRepository> =
            Arc::new(InMemoryUserRepository::builder().build());
        let health_check: Arc<dyn HealthCheckUseCase> =
            Arc::new(HealthCheckService::builder().build());
        let user_registration: Arc<dyn RegisterUserUseCase> = Arc::new(
            UserRegistrationService::builder()
                .repository(user_repository)
                .build()?,
        );

        ApplicationServices::builder()
            .health_check(health_check)
            .user_registration(user_registration)
            .build()
    }

    fn server_addr(settings: &Settings) -> Result<SocketAddr> {
        Ok(format!("{}:{}", settings.server.host, settings.server.port).parse()?)
    }
}
