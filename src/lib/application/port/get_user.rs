//! The `GetUser` use-case port.

use std::future::Future;
use std::pin::Pin;

use crate::domain::NumericID;
use crate::domain::model::Role;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct GetUserCommand {
    caller_id: NumericID,
    user_id: NumericID,
}

impl GetUserCommand {
    #[must_use]
    pub(crate) fn caller_id(&self) -> NumericID {
        self.caller_id
    }

    #[must_use]
    pub(crate) fn new(caller_id: NumericID, user_id: NumericID) -> Self {
        Self { caller_id, user_id }
    }

    #[must_use]
    pub(crate) fn user_id(&self) -> NumericID {
        self.user_id
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct GetUserResponse {
    email: Option<String>,
    id: NumericID,
    role: Role,
    username: String,
}

impl GetUserResponse {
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
pub(crate) enum GetUserError {
    #[error("the authenticated user does not exist")]
    NoSuchCaller,
    #[error("a user with this identifier does not exist")]
    NoSuchUser,
    #[error("only administrators may fetch other users")]
    NotAdmin,
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait GetUserUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: GetUserCommand,
    ) -> Pin<Box<dyn Future<Output = Result<GetUserResponse, GetUserError>> + Send + 'future>>;
}
