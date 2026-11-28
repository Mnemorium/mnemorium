//! The `RegenerateToken` use-case port.

use std::future::Future;
use std::pin::Pin;

use crate::domain::NumericID;
use crate::domain::port::IssuedToken;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct RegenerateTokenCommand {
    user_id: NumericID,
}

impl RegenerateTokenCommand {
    #[must_use]
    pub(crate) fn new(user_id: NumericID) -> Self {
        Self { user_id }
    }

    #[must_use]
    pub(crate) fn user_id(self) -> NumericID {
        self.user_id
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum RegenerateTokenError {
    #[error("no user matches the authenticated caller")]
    NoSuchUser,
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait RegenerateTokenUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: RegenerateTokenCommand,
    ) -> Pin<Box<dyn Future<Output = Result<IssuedToken, RegenerateTokenError>> + Send + 'future>>;
}
