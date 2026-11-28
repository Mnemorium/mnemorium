//! The `ListUsers` use-case port.

use std::future::Future;
use std::pin::Pin;

use crate::domain::NumericID;
use crate::domain::model::Role;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct ListUsersCommand {
    caller_id: NumericID,
    email: Option<String>,
    role: Option<Role>,
    username: Option<String>,
}

impl ListUsersCommand {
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
        email: Option<String>,
        role: Option<Role>,
        username: Option<String>,
    ) -> Self {
        Self {
            caller_id,
            email,
            role,
            username,
        }
    }

    #[must_use]
    pub(crate) fn role(&self) -> Option<Role> {
        self.role
    }

    #[must_use]
    pub(crate) fn username(&self) -> Option<&str> {
        self.username.as_deref()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct ListUsersResponse {
    email: Option<String>,
    id: NumericID,
    role: Role,
    username: String,
}

impl ListUsersResponse {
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
pub(crate) enum ListUsersError {
    #[error("the authenticated user does not exist")]
    NoSuchCaller,
    #[error("only administrators may list users")]
    NotAdmin,
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait ListUsersUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: ListUsersCommand,
    ) -> Pin<
        Box<dyn Future<Output = Result<Vec<ListUsersResponse>, ListUsersError>> + Send + 'future>,
    >;
}
