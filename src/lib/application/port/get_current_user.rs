//! The `GetCurrentUser` use-case port.

use std::future::Future;
use std::pin::Pin;

use crate::domain::NumericID;
use crate::domain::model::Role;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct GetCurrentUserCommand {
    user_id: NumericID,
}

impl GetCurrentUserCommand {
    #[must_use]
    pub(crate) fn new(user_id: NumericID) -> Self {
        Self { user_id }
    }

    #[must_use]
    pub(crate) fn user_id(&self) -> NumericID {
        self.user_id
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct GetCurrentUserResponse {
    email: Option<String>,
    id: NumericID,
    role: Role,
    username: String,
}

impl GetCurrentUserResponse {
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
pub(crate) enum GetCurrentUserError {
    #[error("the authenticated user does not exist")]
    NoSuchUser,
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait GetCurrentUserUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: GetCurrentUserCommand,
    ) -> Pin<
        Box<
            dyn Future<Output = Result<GetCurrentUserResponse, GetCurrentUserError>>
                + Send
                + 'future,
        >,
    >;
}
