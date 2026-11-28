//! The `InstanceState` model.

use std::fmt::{Debug, Formatter, Result as FmtResult};

pub(crate) const SECRET_HEX_LENGTH: usize = 64;

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum InstanceStateError {
    #[error("jwt secret must be a {SECRET_HEX_LENGTH}-character hexadecimal string")]
    InvalidJwtSecret,
    #[error("pepper must be a {SECRET_HEX_LENGTH}-character hexadecimal string")]
    InvalidPepper,
}

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct InstanceState {
    created_at: i64,
    jwt_secret: String,
    pepper: String,
}

impl InstanceState {
    #[must_use]
    pub(crate) fn created_at(&self) -> i64 {
        self.created_at
    }

    #[must_use]
    pub(crate) fn jwt_secret(&self) -> &str {
        &self.jwt_secret
    }

    #[must_use]
    pub(crate) fn pepper(&self) -> &str {
        &self.pepper
    }

    pub(crate) fn try_new(
        created_at: i64,
        pepper: String,
        jwt_secret: String,
    ) -> Result<Self, InstanceStateError> {
        let pepper_is_hex = pepper.len() == SECRET_HEX_LENGTH
            && pepper
                .chars()
                .all(|character| character.is_ascii_hexdigit());
        if !pepper_is_hex {
            return Err(InstanceStateError::InvalidPepper);
        }
        let jwt_secret_is_hex = jwt_secret.len() == SECRET_HEX_LENGTH
            && jwt_secret
                .chars()
                .all(|character| character.is_ascii_hexdigit());
        if !jwt_secret_is_hex {
            return Err(InstanceStateError::InvalidJwtSecret);
        }
        Ok(Self {
            created_at,
            jwt_secret,
            pepper,
        })
    }
}

impl Debug for InstanceState {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.debug_struct("InstanceState")
            .field("created_at", &self.created_at)
            .field("jwt_secret", &"**")
            .field("pepper", &"**")
            .finish_non_exhaustive()
    }
}
