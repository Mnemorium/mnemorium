//! The `IntegrityHash` model.

use std::fmt::{Display, Formatter, Result as FmtResult};

pub(crate) const DIGEST_HEX_LENGTH: usize = 64;

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum IntegrityHashError {
    #[error("the integrity hash must be exactly {expected} characters long")]
    InvalidLength { expected: usize },
    #[error("the integrity hash must be a lowercase hexadecimal string")]
    NonLowercaseHexadecimal,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct IntegrityHash<const LENGTH: usize> {
    value: String,
}

impl<const LENGTH: usize> IntegrityHash<LENGTH> {
    #[must_use]
    pub(crate) fn as_str(&self) -> &str {
        &self.value
    }

    pub(crate) fn try_new(value: String) -> Result<Self, IntegrityHashError> {
        if value.len() != LENGTH {
            return Err(IntegrityHashError::InvalidLength { expected: LENGTH });
        }
        if !value
            .chars()
            .all(|character| character.is_ascii_digit() || ('a'..='f').contains(&character))
        {
            return Err(IntegrityHashError::NonLowercaseHexadecimal);
        }
        Ok(Self { value })
    }
}

impl<const LENGTH: usize> Display for IntegrityHash<LENGTH> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.write_str(&self.value)
    }
}
