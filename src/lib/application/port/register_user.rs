//! The `RegisterUser` use-case port.

use std::future::Future;
use std::pin::Pin;

use crate::domain::NumericID;
use crate::domain::model::Role;
use crate::domain::service::{MAX_USERNAME_LENGTH, MIN_USERNAME_LENGTH};

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct RegisterUserCommand {
    caller_id: NumericID,
    email: Option<String>,
    password: String,
    role: Role,
    username: String,
}

impl RegisterUserCommand {
    #[must_use]
    pub(crate) fn caller_id(&self) -> NumericID {
        self.caller_id
    }

    #[must_use]
    pub(crate) fn email(&self) -> Option<&str> {
        self.email.as_deref()
    }

    #[must_use]
    pub(crate) fn new(
        caller_id: NumericID,
        username: String,
        email: Option<String>,
        password: String,
        role: Role,
    ) -> Self {
        Self {
            caller_id,
            email,
            password,
            role,
            username,
        }
    }

    #[must_use]
    pub(crate) fn password(&self) -> &str {
        &self.password
    }

    #[must_use]
    pub(crate) fn role(&self) -> Role {
        self.role
    }

    #[must_use]
    pub(crate) fn username(&self) -> &str {
        &self.username
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct RegisterUserResponse {
    email: Option<String>,
    id: NumericID,
    role: Role,
    username: String,
}

impl RegisterUserResponse {
    #[must_use]
    pub(crate) fn email(&self) -> Option<&str> {
        self.email.as_deref()
    }

    #[must_use]
    pub(crate) fn id(&self) -> NumericID {
        self.id
    }

    #[must_use]
    pub(crate) fn new(id: NumericID, username: String, email: Option<String>, role: Role) -> Self {
        Self {
            email,
            id,
            role,
            username,
        }
    }

    #[must_use]
    pub(crate) fn role(&self) -> Role {
        self.role
    }

    #[must_use]
    pub(crate) fn username(&self) -> &str {
        &self.username
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum RegisterUserError {
    #[error("email is already taken")]
    EmailAlreadyExists,
    #[error("the caller is not allowed to register the requested role")]
    Forbidden,
    #[error("email has an invalid format")]
    InvalidEmail,
    #[error("password does not satisfy the password policy")]
    InvalidPassword,
    #[error(
        "username must be between {MIN_USERNAME_LENGTH} and {MAX_USERNAME_LENGTH} characters long, and contain no whitespace or NUL character"
    )]
    InvalidUsername,
    #[error("the authenticated user does not exist")]
    NoSuchCaller,
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
    #[error("a user with this username or email already exists")]
    UserAlreadyExists,
    #[error("username is already taken")]
    UsernameAlreadyExists,
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait RegisterUserUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: RegisterUserCommand,
    ) -> Pin<
        Box<dyn Future<Output = Result<RegisterUserResponse, RegisterUserError>> + Send + 'future>,
    >;
}
