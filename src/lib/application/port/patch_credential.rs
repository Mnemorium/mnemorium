//! The `PatchCredential` use-case port.

use std::future::Future;
use std::pin::Pin;

use crate::domain::NumericID;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct PatchCredentialCommand {
    caller_id: NumericID,
    credential_id: NumericID,
    password: String,
}

impl PatchCredentialCommand {
    #[must_use]
    pub(crate) fn caller_id(&self) -> NumericID {
        self.caller_id
    }

    #[must_use]
    pub(crate) fn credential_id(&self) -> NumericID {
        self.credential_id
    }

    #[must_use]
    pub(crate) fn new(caller_id: NumericID, credential_id: NumericID, password: String) -> Self {
        Self {
            caller_id,
            credential_id,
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
pub(crate) enum PatchCredentialError {
    #[error("only the Root Admin may change a credential password")]
    Forbidden,
    #[error("password does not satisfy the password policy")]
    InvalidPassword,
    #[error("the authenticated user does not exist")]
    NoSuchCaller,
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
    #[error("no credential matches the provided identifier")]
    UnknownCredential,
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait PatchCredentialUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: PatchCredentialCommand,
    ) -> Pin<Box<dyn Future<Output = Result<(), PatchCredentialError>> + Send + 'future>>;
}
