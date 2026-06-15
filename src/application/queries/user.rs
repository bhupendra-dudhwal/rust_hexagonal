use crate::domain::user::User;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserView {
    id: String,
    name: String,
    email: String,
}

impl UserView {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn email(&self) -> &str {
        &self.email
    }
}

impl From<User> for UserView {
    fn from(user: User) -> Self {
        Self {
            id: user.id().as_str().to_owned(),
            name: user.name().as_str().to_owned(),
            email: user.email().as_str().to_owned(),
        }
    }
}
