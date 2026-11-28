//! The `UpdateUser` use-case port.

use std::future::Future;
use std::pin::Pin;

use crate::domain::NumericID;
use crate::domain::model::Role;
use crate::domain::service::{MAX_USERNAME_LENGTH, MIN_USERNAME_LENGTH};

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct UpdateUserCommand {
    caller_id: NumericID,
    email: Option<String>,
    role: Option<Role>,
    user_id: NumericID,
    username: Option<String>,
}

impl UpdateUserCommand {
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
        user_id: NumericID,
        username: Option<String>,
        email: Option<String>,
        role: Option<Role>,
    ) -> Self {
        Self {
            caller_id,
            email,
            role,
            user_id,
            username,
        }
    }

    #[must_use]
    pub(crate) fn role(&self) -> Option<Role> {
        self.role
    }

    #[must_use]
    pub(crate) fn user_id(&self) -> NumericID {
        self.user_id
    }

    #[must_use]
    pub(crate) fn username(&self) -> Option<&str> {
        self.username.as_deref()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct UpdateUserResponse {
    email: Option<String>,
    id: NumericID,
    role: Role,
    username: String,
}

impl UpdateUserResponse {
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
pub(crate) enum UpdateUserError {
    #[error("email is already taken")]
    EmailAlreadyExists,
    #[error("email has an invalid format")]
    InvalidEmail,
    #[error(
        "username must be between {MIN_USERNAME_LENGTH} and {MAX_USERNAME_LENGTH} characters long, and contain no whitespace or NUL character"
    )]
    InvalidUsername,
    #[error("the authenticated user does not exist")]
    NoSuchCaller,
    #[error("a user with this identifier does not exist")]
    NoSuchUser,
    #[error("only administrators may update users")]
    NotAdmin,
    #[error("only the Root Admin may change the role of a user")]
    RoleChangeForbidden,
    #[error("the targeted user cannot be modified by this caller")]
    TargetNotModifiable,
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
    #[error("a user with this username or email already exists")]
    UserAlreadyExists,
    #[error("username is already taken")]
    UsernameAlreadyExists,
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait UpdateUserUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: UpdateUserCommand,
    ) -> Pin<Box<dyn Future<Output = Result<UpdateUserResponse, UpdateUserError>> + Send + 'future>>;
}
