//! The `PasswordGenerator` port.

use std::future::Future;

use crate::domain::port::PasswordGeneratorError;

#[cfg_attr(test, mockall::automock)]
pub(crate) trait PasswordGenerator: Send + Sync {
    fn generate(&self) -> impl Future<Output = Result<String, PasswordGeneratorError>> + Send;
}
