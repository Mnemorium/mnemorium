//! The `PasswordHasher` port.

use std::future::Future;

use crate::domain::port::PasswordHasherError;

#[cfg_attr(test, mockall::automock)]
pub(crate) trait PasswordHasher: Send + Sync {
    fn hash_password(
        &self,
        password: &str,
    ) -> impl Future<Output = Result<String, PasswordHasherError>> + Send;

    fn verify_password(
        &self,
        password: &str,
        hash: &str,
    ) -> impl Future<Output = Result<bool, PasswordHasherError>> + Send;
}
