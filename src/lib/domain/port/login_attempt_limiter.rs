//! The `LoginAttemptLimiter` port.

use std::time::Duration;

use crate::domain::NumericID;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) enum LoginAttemptKey {
    Identifier(String),
    User(NumericID),
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait LoginAttemptLimiter: Send + Sync {
    fn check(&self, key: LoginAttemptKey) -> Option<Duration>;
}
