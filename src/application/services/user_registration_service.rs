use std::sync::Arc;

use anyhow::{Result, anyhow};
use async_trait::async_trait;

use crate::{
    application::{
        commands::CreateUserCommand,
        ports::{
            inbound::{RegisterUserError, RegisterUserUseCase},
            outbound::UserRepository,
        },
        queries::UserView,
    },
    domain::user::NewUser,
};

#[derive(Clone)]
pub struct UserRegistrationService {
    repository: Arc<dyn UserRepository>,
}

impl UserRegistrationService {
    pub fn builder() -> UserRegistrationServiceBuilder {
        UserRegistrationServiceBuilder::default()
    }
}

#[derive(Default)]
pub struct UserRegistrationServiceBuilder {
    repository: Option<Arc<dyn UserRepository>>,
}

impl UserRegistrationServiceBuilder {
    pub fn repository(mut self, repository: Arc<dyn UserRepository>) -> Self {
        self.repository = Some(repository);
        self
    }

    pub fn build(self) -> Result<UserRegistrationService> {
        Ok(UserRegistrationService {
            repository: self
                .repository
                .ok_or_else(|| anyhow!("user repository is required"))?,
        })
    }
}

#[async_trait]
impl RegisterUserUseCase for UserRegistrationService {
    async fn register(&self, command: CreateUserCommand) -> Result<UserView, RegisterUserError> {
        let draft = NewUser::new(command.name, command.email)?;
        let user = self.repository.save(draft).await?;

        Ok(user.into())
    }
}
