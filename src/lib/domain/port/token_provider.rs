//! The `TokenProvider` port.

use std::fmt::{Debug, Formatter, Result as FmtResult};
use std::future::Future;

use crate::domain::NumericID;
use crate::domain::port::TokenProviderError;

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct IssuedToken {
    expires_in: u64,
    value: String,
}

impl IssuedToken {
    #[must_use]
    pub(crate) fn expires_in(&self) -> u64 {
        self.expires_in
    }

    #[must_use]
    pub(crate) fn new(value: String, expires_in: u64) -> Self {
        Self { expires_in, value }
    }

    #[must_use]
    pub(crate) fn value(&self) -> &str {
        &self.value
    }
}

impl Debug for IssuedToken {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.debug_struct("IssuedToken")
            .field("expires_in", &self.expires_in)
            .field("value", &"**")
            .finish_non_exhaustive()
    }
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait TokenProvider: Send + Sync {
    fn issue(
        &self,
        user_id: NumericID,
    ) -> impl Future<Output = Result<IssuedToken, TokenProviderError>> + Send;

    fn validate(
        &self,
        token: &str,
    ) -> impl Future<Output = Result<NumericID, TokenProviderError>> + Send;
}
