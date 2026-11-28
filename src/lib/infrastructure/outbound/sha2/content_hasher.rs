//! The SHA-256 content hasher.

use sha2::{Digest as _, Sha256};

use crate::domain::model::{DIGEST_HEX_LENGTH, IntegrityHash};
use crate::domain::port::{ContentHasher, ContentHasherError, ContentHasherSession};

#[derive(Debug, Default)]
pub(crate) struct Sha2ContentHasher;

impl ContentHasher for Sha2ContentHasher {
    fn hasher(&self) -> Box<dyn ContentHasherSession> {
        Box::new(Sha2ContentHasherSession {
            hasher: Sha256::new(),
        })
    }
}

struct Sha2ContentHasherSession {
    hasher: Sha256,
}

impl ContentHasherSession for Sha2ContentHasherSession {
    fn finalize(self: Box<Self>) -> Result<IntegrityHash<DIGEST_HEX_LENGTH>, ContentHasherError> {
        let bytes = self.hasher.finalize();
        let hex = {
            use std::fmt::Write as _;

            let mut hex = String::with_capacity(bytes.len().saturating_mul(2));
            for byte in &bytes {
                let _result = write!(hex, "{byte:02x}");
            }
            hex
        };
        IntegrityHash::try_new(hex).map_err(|error| ContentHasherError::Unknown(error.into()))
    }

    fn update(&mut self, bytes: &[u8]) {
        self.hasher.update(bytes);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error;

    const DIGEST_1234: &str = "03ac674216f3e15c761ee1a5e255f067953623c8b388b4459e13f978d7c846f4";

    const DIGEST_EMPTY: &str = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";

    fn hash(chunks: &[&[u8]]) -> Result<IntegrityHash<DIGEST_HEX_LENGTH>, ContentHasherError> {
        let mut session = Sha2ContentHasher.hasher();
        for chunk in chunks {
            session.update(chunk);
        }
        session.finalize()
    }

    #[test]
    fn hasher_hashes_incrementally() -> Result<(), Box<dyn Error>> {
        // Act
        let digest = hash(&[b"12", b"34"])?;

        // Assert
        assert_eq!(digest.as_str(), hash(&[b"1234"])?.as_str());
        Ok(())
    }

    #[test]
    fn hasher_produces_a_digest_of_the_domain_width() -> Result<(), Box<dyn Error>> {
        // Act
        let digest = hash(&[b"1234"])?;

        // Assert
        assert_eq!(digest.as_str().len(), DIGEST_HEX_LENGTH);
        Ok(())
    }

    #[test]
    fn hasher_hashes_the_empty_input() -> Result<(), Box<dyn Error>> {
        // Act
        let digest = hash(&[])?;

        // Assert
        assert_eq!(digest.as_str(), DIGEST_EMPTY);
        Ok(())
    }

    #[test]
    fn hasher_matches_the_known_sha256_vector() -> Result<(), Box<dyn Error>> {
        // Act
        let digest = hash(&[b"1234"])?;

        // Assert
        assert_eq!(digest.as_str(), DIGEST_1234);
        Ok(())
    }
}
