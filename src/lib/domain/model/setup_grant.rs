//! The `SetupGrant` model.

use std::fmt::{Debug, Formatter, Result as FmtResult};

use chrono::NaiveDateTime;

use crate::domain::NumericID;

pub(crate) const SETUP_GRANT_ID: NumericID = 0;

pub(crate) const MIN_SETUP_GRANT_NONCE_LENGTH: usize = 32;

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum SetupGrantError {
    #[error("setup grant expiry must be in the future")]
    ExpiryInPast,
    #[error("setup grant nonce must be at least {MIN_SETUP_GRANT_NONCE_LENGTH} characters long")]
    NonceTooShort,
}

#[derive(Clone, PartialEq, Eq)]
pub(crate) struct SetupGrant {
    consumed_at: Option<NaiveDateTime>,
    expires_at: NaiveDateTime,
    id: NumericID,
    nonce: String,
}

impl SetupGrant {
    #[must_use]
    pub(crate) fn consumed_at(&self) -> Option<NaiveDateTime> {
        self.consumed_at
    }

    #[must_use]
    pub(crate) fn expires_at(&self) -> NaiveDateTime {
        self.expires_at
    }

    pub(crate) fn from_stored(
        id: NumericID,
        nonce: String,
        expires_at: NaiveDateTime,
        consumed_at: Option<NaiveDateTime>,
    ) -> Result<Self, SetupGrantError> {
        Self::validate_nonce(&nonce)?;
        Ok(Self {
            consumed_at,
            expires_at,
            id,
            nonce,
        })
    }

    #[must_use]
    pub(crate) fn id(&self) -> NumericID {
        self.id
    }

    #[must_use]
    pub(crate) fn is_live(&self, now: NaiveDateTime) -> bool {
        self.consumed_at.is_none() && self.expires_at > now
    }

    #[must_use]
    pub(crate) fn nonce(&self) -> &str {
        &self.nonce
    }

    pub(crate) fn renew(
        &self,
        nonce: String,
        expires_at: NaiveDateTime,
        now: NaiveDateTime,
    ) -> Result<Self, SetupGrantError> {
        if expires_at <= now {
            return Err(SetupGrantError::ExpiryInPast);
        }
        Self::from_stored(self.id, nonce, expires_at, None)
    }

    pub(crate) fn try_new(
        nonce: String,
        expires_at: NaiveDateTime,
        now: NaiveDateTime,
    ) -> Result<Self, SetupGrantError> {
        if expires_at <= now {
            return Err(SetupGrantError::ExpiryInPast);
        }
        Self::from_stored(SETUP_GRANT_ID, nonce, expires_at, None)
    }

    fn validate_nonce(nonce: &str) -> Result<(), SetupGrantError> {
        if nonce.chars().count() < MIN_SETUP_GRANT_NONCE_LENGTH {
            return Err(SetupGrantError::NonceTooShort);
        }
        Ok(())
    }
}

impl Debug for SetupGrant {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.debug_struct("SetupGrant")
            .field("consumed_at", &self.consumed_at)
            .field("expires_at", &self.expires_at)
            .field("id", &self.id)
            .field("nonce", &"**")
            .finish_non_exhaustive()
    }
}
