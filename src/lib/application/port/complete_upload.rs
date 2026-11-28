//! The `CompleteUpload` use-case port.

use std::future::Future;
use std::pin::Pin;

use crate::domain::NumericID;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct CompleteUploadCommand {
    upload_id: NumericID,
    user_id: NumericID,
}

impl CompleteUploadCommand {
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct CompleteUploadResponse {
    file_id: NumericID,
    is_finished: bool,
}

impl CompleteUploadResponse {
    #[must_use]
    pub(crate) fn file_id(&self) -> NumericID {
        self.file_id
    }

    #[must_use]
    pub(crate) fn is_finished(&self) -> bool {
        self.is_finished
    }

    #[must_use]
    pub(crate) fn new(file_id: NumericID, is_finished: bool) -> Self {
        Self {
            file_id,
            is_finished,
        }
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum CompleteUploadError {
    #[error("another completion of the upload session is in progress")]
    CompletionInProgress,
    #[error("the upload session has expired")]
    Expired,
    #[error("the upload session is not complete")]
    Incomplete,
    #[error("the integrity hash does not match the declared one")]
    IntegrityMismatch,
    #[error("the media library is unavailable")]
    LibraryUnavailable,
    #[error("the authenticated user does not exist")]
    NoSuchCaller,
    #[error("no upload session matches this identifier")]
    NoSuchUpload,
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
    #[error("the completed upload is not a supported media file")]
    UnsupportedMedia,
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait CompleteUploadUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: CompleteUploadCommand,
    ) -> Pin<
        Box<
            dyn Future<Output = Result<CompleteUploadResponse, CompleteUploadError>>
                + Send
                + 'future,
        >,
    >;
}
