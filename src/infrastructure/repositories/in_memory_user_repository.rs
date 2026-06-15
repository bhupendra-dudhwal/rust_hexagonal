use std::{
    collections::HashMap,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
};

use async_trait::async_trait;
use tokio::sync::RwLock;

use crate::{
    application::ports::outbound::{UserRepository, UserRepositoryError},
    domain::user::{NewUser, User, UserId},
};

#[derive(Clone)]
pub struct InMemoryUserRepository {
    inner: Arc<InMemoryUserRepositoryInner>,
}

impl InMemoryUserRepository {
    pub fn builder() -> InMemoryUserRepositoryBuilder {
        InMemoryUserRepositoryBuilder::default()
    }
}

struct InMemoryUserRepositoryInner {
    sequence: AtomicU64,
    users_by_email: RwLock<HashMap<String, User>>,
}

pub struct InMemoryUserRepositoryBuilder {
    initial_sequence: u64,
}

impl Default for InMemoryUserRepositoryBuilder {
    fn default() -> Self {
        Self {
            initial_sequence: 1,
        }
    }
}

impl InMemoryUserRepositoryBuilder {
    pub fn initial_sequence(mut self, initial_sequence: u64) -> Self {
        self.initial_sequence = initial_sequence.max(1);
        self
    }

    pub fn build(self) -> InMemoryUserRepository {
        InMemoryUserRepository {
            inner: Arc::new(InMemoryUserRepositoryInner {
                sequence: AtomicU64::new(self.initial_sequence),
                users_by_email: RwLock::new(HashMap::new()),
            }),
        }
    }
}

#[async_trait]
impl UserRepository for InMemoryUserRepository {
    async fn save(&self, draft: NewUser) -> Result<User, UserRepositoryError> {
        let email = draft.email().as_str().to_owned();
        let mut users = self.inner.users_by_email.write().await;

        if users.contains_key(&email) {
            return Err(UserRepositoryError::Conflict(
                "email address already exists".to_owned(),
            ));
        }

        let sequence = self.inner.sequence.fetch_add(1, Ordering::Relaxed);
        let id = UserId::new(format!("usr_{sequence:012}"))
            .map_err(|error| UserRepositoryError::Persistence(error.to_string()))?;
        let user = User::create(id, draft);

        users.insert(email, user.clone());

        Ok(user)
    }
}
