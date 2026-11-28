//! The `LoginUser` use-case port.

use std::future::Future;
use std::pin::Pin;
use std::time::Duration;

use crate::domain::port::IssuedToken;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct LoginUserCommand {
    identifier: String,
    password: String,
}

impl LoginUserCommand {
    #[must_use]
    pub(crate) fn identifier(&self) -> &str {
        &self.identifier
    }

    #[must_use]
    pub(crate) fn new(identifier: String, password: String) -> Self {
        Self {
            identifier,
            password,
        }
    }

    #[must_use]
    pub(crate) fn password(&self) -> &str {
        &self.password
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum LoginUserError {
    #[error("no user matches the provided identifier")]
    InvalidIdentifier,
    #[error("the password does not match the stored hash")]
    InvalidPassword,
    #[error("too many authentication attempts; retry in {} seconds", .0.as_secs())]
    RateLimited(Duration),
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait LoginUserUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: LoginUserCommand,
    ) -> Pin<Box<dyn Future<Output = Result<IssuedToken, LoginUserError>> + Send + 'future>>;
}
