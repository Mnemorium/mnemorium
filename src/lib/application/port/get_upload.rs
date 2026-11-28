//! The `GetUpload` use-case port.

use std::future::Future;
use std::pin::Pin;

use chrono::NaiveDateTime;

use crate::domain::NumericID;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct GetUploadCommand {
    upload_id: NumericID,
    user_id: NumericID,
}

impl GetUploadCommand {
    #[must_use]
    pub(crate) fn new(upload_id: NumericID, user_id: NumericID) -> Self {
        Self { upload_id, user_id }
    }

    #[must_use]
    pub(crate) fn upload_id(&self) -> NumericID {
        self.upload_id
    }

    #[must_use]
    pub(crate) fn user_id(&self) -> NumericID {
        self.user_id
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct GetUploadResponse {
    bitmap: String,
    expires_at: NaiveDateTime,
    file_id: Option<NumericID>,
    is_finished: bool,
    total_chunks: usize,
}

impl GetUploadResponse {
    #[must_use]
    pub(crate) fn bitmap(&self) -> &str {
        &self.bitmap
    }

    #[must_use]
    pub(crate) fn expires_at(&self) -> NaiveDateTime {
        self.expires_at
    }

    #[must_use]
    pub(crate) fn file_id(&self) -> Option<NumericID> {
        self.file_id
    }

    #[must_use]
    pub(crate) fn is_finished(&self) -> bool {
        self.is_finished
    }

    #[must_use]
    pub(crate) fn new(
        bitmap: String,
        total_chunks: usize,
        expires_at: NaiveDateTime,
        is_finished: bool,
        file_id: Option<NumericID>,
    ) -> Self {
        Self {
            bitmap,
            expires_at,
            file_id,
            is_finished,
            total_chunks,
        }
    }

    #[must_use]
    pub(crate) fn total_chunks(&self) -> usize {
        self.total_chunks
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum GetUploadError {
    #[error("the authenticated user does not exist")]
    NoSuchCaller,
    #[error("no upload session matches this identifier")]
    NoSuchUpload,
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait GetUploadUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: GetUploadCommand,
    ) -> Pin<Box<dyn Future<Output = Result<GetUploadResponse, GetUploadError>> + Send + 'future>>;
}
