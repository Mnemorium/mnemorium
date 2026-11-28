//! The `Credential` model.

use std::fmt::{Debug, Formatter, Result as FmtResult};

use chrono::NaiveDateTime;

use crate::domain::NumericID;

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum CredentialError {
    #[error("password hash must not be empty")]
    PasswordHashEmpty,
}

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct Credential {
    id: NumericID,
    password_hash: String,
    updated_at: NaiveDateTime,
}

impl Credential {
    #[must_use]
    pub(crate) fn id(&self) -> NumericID {
        self.id
    }

    #[must_use]
    pub(crate) fn password_hash(&self) -> &str {
        &self.password_hash
    }

    pub(crate) fn try_new(
        id: NumericID,
        password_hash: String,
        updated_at: NaiveDateTime,
    ) -> Result<Self, CredentialError> {
        let validated_hash = Self::validate_password_hash(password_hash)?;
        Ok(Self {
            id,
            password_hash: validated_hash,
            updated_at,
        })
    }

    #[must_use]
    pub(crate) fn updated_at(&self) -> NaiveDateTime {
        self.updated_at
    }

    fn validate_password_hash(password_hash: String) -> Result<String, CredentialError> {
        if password_hash.is_empty() {
            return Err(CredentialError::PasswordHashEmpty);
        }
        Ok(password_hash)
    }
}

impl Debug for Credential {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.debug_struct("Credential")
            .field("id", &self.id)
            .field("password_hash", &"**")
            .field("updated_at", &self.updated_at)
            .finish_non_exhaustive()
    }
}
