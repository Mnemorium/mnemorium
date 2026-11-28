//! The `ContentHasher` port.

use crate::domain::model::{DIGEST_HEX_LENGTH, IntegrityHash};
use crate::domain::port::ContentHasherError;

#[cfg_attr(test, mockall::automock)]
pub(crate) trait ContentHasher: Send + Sync {
    fn hasher(&self) -> Box<dyn ContentHasherSession>;
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait ContentHasherSession: Send + Sync {
    fn finalize(self: Box<Self>) -> Result<IntegrityHash<DIGEST_HEX_LENGTH>, ContentHasherError>;

    fn update(&mut self, bytes: &[u8]);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn requires_send_sync<T: Send + Sync + ?Sized>() {}

    #[test]
    fn content_hasher_session_is_send_and_sync() {
        // Act & Assert
        requires_send_sync::<dyn ContentHasherSession>();
    }
}
