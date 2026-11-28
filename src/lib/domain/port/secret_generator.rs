//! The `SecretGenerator` port.

use std::future::Future;

use crate::domain::port::SecretGeneratorError;

#[cfg_attr(test, mockall::automock)]
pub(crate) trait SecretGenerator: Send + Sync {
    fn generate(
        &self,
        length: u32,
    ) -> impl Future<Output = Result<Vec<u8>, SecretGeneratorError>> + Send;
}
