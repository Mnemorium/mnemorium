//! The `DeleteUser` use-case port.

use std::future::Future;
use std::pin::Pin;

use crate::domain::NumericID;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct DeleteUserCommand {
    caller_id: NumericID,
    user_id: NumericID,
}

impl DeleteUserCommand {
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

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum DeleteUserError {
    #[error("the authenticated user does not exist")]
    NoSuchCaller,
    #[error("a user with this identifier does not exist")]
    NoSuchUser,
    #[error("only administrators may delete users")]
    NotAdmin,
    #[error("the targeted user cannot be deleted by this caller")]
    TargetNotModifiable,
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait DeleteUserUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: DeleteUserCommand,
    ) -> Pin<Box<dyn Future<Output = Result<(), DeleteUserError>> + Send + 'future>>;
}
