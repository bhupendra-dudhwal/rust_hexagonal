use std::{error::Error, fmt};

const MAX_USER_NAME_LEN: usize = 100;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserId(String);

impl UserId {
    pub fn new(value: impl Into<String>) -> Result<Self, UserValidationError> {
        let value = value.into();

        if value.trim().is_empty() {
            return Err(UserValidationError::EmptyUserId);
        }

        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserName(String);

impl UserName {
    pub fn new(value: impl Into<String>) -> Result<Self, UserValidationError> {
        let value = value.into().trim().to_owned();

        if value.is_empty() {
            return Err(UserValidationError::EmptyName);
        }

        if value.len() > MAX_USER_NAME_LEN {
            return Err(UserValidationError::NameTooLong {
                max: MAX_USER_NAME_LEN,
            });
        }

        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct EmailAddress(String);

impl EmailAddress {
    pub fn new(value: impl Into<String>) -> Result<Self, UserValidationError> {
        let value = value.into().trim().to_lowercase();

        if !Self::is_valid(&value) {
            return Err(UserValidationError::InvalidEmail);
        }

        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    fn is_valid(value: &str) -> bool {
        let Some((local, domain)) = value.split_once('@') else {
            return false;
        };

        !local.is_empty()
            && !domain.is_empty()
            && domain.contains('.')
            && !domain.starts_with('.')
            && !domain.ends_with('.')
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewUser {
    name: UserName,
    email: EmailAddress,
}

impl NewUser {
    pub fn new(
        name: impl Into<String>,
        email: impl Into<String>,
    ) -> Result<Self, UserValidationError> {
        Ok(Self {
            name: UserName::new(name)?,
            email: EmailAddress::new(email)?,
        })
    }

    pub fn name(&self) -> &UserName {
        &self.name
    }

    pub fn email(&self) -> &EmailAddress {
        &self.email
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct User {
    id: UserId,
    name: UserName,
    email: EmailAddress,
}

impl User {
    pub fn create(id: UserId, draft: NewUser) -> Self {
        Self {
            id,
            name: draft.name,
            email: draft.email,
        }
    }

    pub fn id(&self) -> &UserId {
        &self.id
    }

    pub fn name(&self) -> &UserName {
        &self.name
    }

    pub fn email(&self) -> &EmailAddress {
        &self.email
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UserValidationError {
    EmptyUserId,
    EmptyName,
    NameTooLong { max: usize },
    InvalidEmail,
}

impl fmt::Display for UserValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyUserId => write!(f, "user id is required"),
            Self::EmptyName => write!(f, "user name is required"),
            Self::NameTooLong { max } => write!(f, "user name must be {max} characters or fewer"),
            Self::InvalidEmail => write!(f, "email address is invalid"),
        }
    }
}

impl Error for UserValidationError {}

#[cfg(test)]
mod tests {
    use super::{EmailAddress, NewUser, UserValidationError};

    #[test]
    fn trims_and_normalizes_user_input() {
        let user = NewUser::new(" Bhupendra ", " DEV@Example.COM ").expect("valid user");

        assert_eq!(user.name().as_str(), "Bhupendra");
        assert_eq!(user.email().as_str(), "dev@example.com");
    }

    #[test]
    fn rejects_invalid_email() {
        let error = EmailAddress::new("not-an-email").expect_err("invalid email");

        assert_eq!(error, UserValidationError::InvalidEmail);
    }
}
