//! The `DeleteGallery` use-case port.

use std::future::Future;
use std::pin::Pin;

use crate::domain::NumericID;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct DeleteGalleryCommand {
    caller_id: NumericID,
    gallery_id: NumericID,
}

impl DeleteGalleryCommand {
    #[must_use]
    pub(crate) fn caller_id(&self) -> NumericID {
        self.caller_id
    }

    #[must_use]
    pub(crate) fn gallery_id(&self) -> NumericID {
        self.gallery_id
    }

    #[must_use]
    pub(crate) fn new(caller_id: NumericID, gallery_id: NumericID) -> Self {
        Self {
            caller_id,
            gallery_id,
        }
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum DeleteGalleryError {
    #[error("the default gallery cannot be deleted")]
    DefaultGallery,
    #[error("only the owner may delete this gallery")]
    Forbidden,
    #[error("the authenticated user does not exist")]
    NoSuchCaller,
    #[error("a gallery with this identifier does not exist")]
    NoSuchGallery,
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait DeleteGalleryUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: DeleteGalleryCommand,
    ) -> Pin<Box<dyn Future<Output = Result<(), DeleteGalleryError>> + Send + 'future>>;
}
