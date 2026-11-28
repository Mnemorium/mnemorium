//! The `CancelUpload` use-case port.

use std::future::Future;
use std::pin::Pin;

use crate::domain::NumericID;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct CancelUploadCommand {
    upload_id: NumericID,
    user_id: NumericID,
}

impl CancelUploadCommand {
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

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum CancelUploadError {
    #[error("the authenticated user does not exist")]
    NoSuchCaller,
    #[error("no upload session matches this identifier")]
    NoSuchUpload,
    #[error("the upload session cannot be cancelled")]
    NotCancellable,
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait CancelUploadUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: CancelUploadCommand,
    ) -> Pin<Box<dyn Future<Output = Result<(), CancelUploadError>> + Send + 'future>>;
}
