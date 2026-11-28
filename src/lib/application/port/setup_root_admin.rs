//! The `SetupRootAdmin` use-case port.

use std::fmt::{Debug, Formatter, Result as FmtResult};
use std::future::Future;
use std::pin::Pin;
use std::time::Duration;

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct SetupRootAdminCommand {
    email: Option<String>,
    password: String,
    token: String,
}

impl SetupRootAdminCommand {
    #[must_use]
    pub(crate) fn email(&self) -> Option<&str> {
        self.email.as_deref()
    }

    #[must_use]
    pub(crate) fn new(email: Option<String>, password: String, token: String) -> Self {
        Self {
            email,
            password,
            token,
        }
    }

    #[must_use]
    pub(crate) fn password(&self) -> &str {
        &self.password
    }

    #[must_use]
    pub(crate) fn token(&self) -> &str {
        &self.token
    }
}

impl Debug for SetupRootAdminCommand {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.debug_struct("SetupRootAdminCommand")
            .field("email", &"**")
            .field("password", &"**")
            .field("token", &"**")
            .finish_non_exhaustive()
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum SetupRootAdminError {
    #[error("email is already taken")]
    EmailTaken,
    #[error("email has an invalid format")]
    InvalidEmail,
    #[error("the setup token is invalid")]
    InvalidToken,
    #[error("too many setup attempts; retry in {} seconds", wait.as_secs().max(1))]
    RateLimited { wait: Duration },
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
    #[error("the password does not satisfy the credential policy")]
    WeakPassword,
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait SetupRootAdminUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: SetupRootAdminCommand,
    ) -> Pin<Box<dyn Future<Output = Result<(), SetupRootAdminError>> + Send + 'future>>;
}
