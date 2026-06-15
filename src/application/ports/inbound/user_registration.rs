use std::{error::Error, fmt};

use async_trait::async_trait;

use crate::{
    application::{
        commands::CreateUserCommand, ports::outbound::UserRepositoryError, queries::UserView,
    },
    domain::user::UserValidationError,
};

#[async_trait]
pub trait RegisterUserUseCase: Send + Sync {
    async fn register(&self, command: CreateUserCommand) -> Result<UserView, RegisterUserError>;
}

#[derive(Debug)]
pub enum RegisterUserError {
    Validation(UserValidationError),
    EmailAlreadyExists,
    Repository(String),
}

impl fmt::Display for RegisterUserError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Validation(error) => write!(f, "{error}"),
            Self::EmailAlreadyExists => write!(f, "email address is already registered"),
            Self::Repository(message) => write!(f, "user repository error: {message}"),
        }
    }
}

impl Error for RegisterUserError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Validation(error) => Some(error),
            Self::EmailAlreadyExists | Self::Repository(_) => None,
        }
    }
}

impl From<UserValidationError> for RegisterUserError {
    fn from(error: UserValidationError) -> Self {
        Self::Validation(error)
    }
}

impl From<UserRepositoryError> for RegisterUserError {
    fn from(error: UserRepositoryError) -> Self {
        match error {
            UserRepositoryError::Conflict(_) => Self::EmailAlreadyExists,
            UserRepositoryError::Persistence(message) => Self::Repository(message),
        }
    }
}
