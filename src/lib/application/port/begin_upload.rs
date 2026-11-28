//! The `BeginUpload` use-case port.

use std::future::Future;
use std::pin::Pin;

use chrono::NaiveDateTime;

use crate::domain::NumericID;
use crate::domain::model::{DIGEST_HEX_LENGTH, IntegrityHash};

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct BeginUploadCommand {
    content_type: String,
    file_name: String,
    file_size: u64,
    integrity_hash: IntegrityHash<DIGEST_HEX_LENGTH>,
    user_id: NumericID,
}

impl BeginUploadCommand {
    #[must_use]
    pub(crate) fn content_type(&self) -> &str {
        &self.content_type
    }

    #[must_use]
    pub(crate) fn file_name(&self) -> &str {
        &self.file_name
    }

    #[must_use]
    pub(crate) fn file_size(&self) -> u64 {
        self.file_size
    }

    #[must_use]
    pub(crate) fn integrity_hash(&self) -> &IntegrityHash<DIGEST_HEX_LENGTH> {
        &self.integrity_hash
    }

    #[must_use]
    pub(crate) fn new(
        file_name: String,
        file_size: u64,
        content_type: String,
        integrity_hash: IntegrityHash<DIGEST_HEX_LENGTH>,
        user_id: NumericID,
    ) -> Self {
        Self {
            content_type,
            file_name,
            file_size,
            integrity_hash,
            user_id,
        }
    }

    #[must_use]
    pub(crate) fn user_id(&self) -> NumericID {
        self.user_id
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct BeginUploadResponse {
    chunk_size: u64,
    expires_at: NaiveDateTime,
    upload_id: NumericID,
}

impl BeginUploadResponse {
    #[must_use]
    pub(crate) fn chunk_size(&self) -> u64 {
        self.chunk_size
    }

    #[must_use]
    pub(crate) fn expires_at(&self) -> NaiveDateTime {
        self.expires_at
    }

    #[must_use]
    pub(crate) fn new(upload_id: NumericID, chunk_size: u64, expires_at: NaiveDateTime) -> Self {
        Self {
            chunk_size,
            expires_at,
            upload_id,
        }
    }

    #[must_use]
    pub(crate) fn upload_id(&self) -> NumericID {
        self.upload_id
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum BeginUploadError {
    #[error("the file size exceeds the maximum allowed size")]
    FileTooLarge,
    #[error("the file name is invalid")]
    InvalidFileName,
    #[error("the file size must be greater than zero")]
    InvalidFileSize,
    #[error("the media library is unavailable")]
    LibraryUnavailable,
    #[error("the authenticated user does not exist")]
    NoSuchCaller,
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
    #[error("the declared content type is not a supported media type")]
    UnsupportedMediaType,
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait BeginUploadUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: BeginUploadCommand,
    ) -> Pin<Box<dyn Future<Output = Result<BeginUploadResponse, BeginUploadError>> + Send + 'future>>;
}
