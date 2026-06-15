use std::{error::Error, fmt};

use async_trait::async_trait;

use crate::domain::user::{NewUser, User};

#[async_trait]
pub trait UserRepository: Send + Sync {
    async fn save(&self, user: NewUser) -> Result<User, UserRepositoryError>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UserRepositoryError {
    Conflict(String),
    Persistence(String),
}

impl fmt::Display for UserRepositoryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Conflict(message) => write!(f, "conflict: {message}"),
            Self::Persistence(message) => write!(f, "persistence failure: {message}"),
        }
    }
}

impl Error for UserRepositoryError {}
