//! The `File` model.

use chrono::{NaiveDate, NaiveDateTime};

use crate::domain::NumericID;
use crate::domain::model::{AssetOwner, DIGEST_HEX_LENGTH, IntegrityHash, IntegrityHashError};

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum FileError {
    #[error(transparent)]
    IntegrityHash(#[from] IntegrityHashError),
    #[error("size_bytes must not be negative")]
    InvalidSizeBytes,
    #[error("path must not be empty")]
    PathEmpty,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) enum Origin {
    #[default]
    Scanned,
    Uploaded,
}

impl Origin {
    #[must_use]
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Scanned => "SCANNED",
            Self::Uploaded => "UPLOADED",
        }
    }

    #[must_use]
    pub(crate) fn parse(value: &str) -> Option<Self> {
        match value {
            "SCANNED" => Some(Self::Scanned),
            "UPLOADED" => Some(Self::Uploaded),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct File {
    id: NumericID,
    integrity_hash: Option<IntegrityHash<DIGEST_HEX_LENGTH>>,
    is_public: bool,
    mime_type_id: String,
    modified_at: NaiveDateTime,
    origin: Origin,
    owner: Option<AssetOwner>,
    path: String,
    size_bytes: i64,
    uploaded_at: NaiveDate,
    user_id: NumericID,
}

impl File {
    #[must_use]
    pub(crate) fn id(&self) -> NumericID {
        self.id
    }

    #[must_use]
    pub(crate) fn integrity_hash(&self) -> Option<&IntegrityHash<DIGEST_HEX_LENGTH>> {
        self.integrity_hash.as_ref()
    }

    #[must_use]
    pub(crate) fn is_public(&self) -> bool {
        self.is_public
    }

    #[must_use]
    pub(crate) fn mime_type_id(&self) -> &str {
        &self.mime_type_id
    }

    #[must_use]
    pub(crate) fn modified_at(&self) -> NaiveDateTime {
        self.modified_at
    }

    #[must_use]
    pub(crate) fn origin(&self) -> Origin {
        self.origin
    }

    #[must_use]
    pub(crate) fn path(&self) -> &str {
        &self.path
    }

    pub(crate) fn set_path(&mut self, path: String) -> Result<(), FileError> {
        self.path = Self::validate_path(path)?;
        Ok(())
    }

    #[must_use]
    pub(crate) fn size_bytes(&self) -> i64 {
        self.size_bytes
    }

    pub(crate) fn try_new(
        id: NumericID,
        path: String,
        user_id: NumericID,
        is_public: bool,
        mime_type_id: String,
        uploaded_at: NaiveDate,
        size_bytes: i64,
        modified_at: NaiveDateTime,
        integrity_hash: Option<IntegrityHash<DIGEST_HEX_LENGTH>>,
        origin: Option<Origin>,
    ) -> Result<Self, FileError> {
        let validated_path = Self::validate_path(path)?;
        if size_bytes < 0 {
            return Err(FileError::InvalidSizeBytes);
        }
        Ok(Self {
            id,
            integrity_hash,
            is_public,
            mime_type_id,
            modified_at,
            origin: origin.unwrap_or_default(),
            owner: None,
            path: validated_path,
            size_bytes,
            uploaded_at,
            user_id,
        })
    }

    #[must_use]
    pub(crate) fn uploaded_at(&self) -> NaiveDate {
        self.uploaded_at
    }

    #[must_use]
    pub(crate) fn user_id(&self) -> NumericID {
        self.user_id
    }

    fn validate_path(path: String) -> Result<String, FileError> {
        if path.is_empty() {
            Err(FileError::PathEmpty)
        } else {
            Ok(path)
        }
    }

    #[must_use]
    pub(crate) fn with_owner(self, owner: Option<AssetOwner>) -> Self {
        Self { owner, ..self }
    }
}
