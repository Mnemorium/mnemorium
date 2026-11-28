//! The `DeleteGalleryItem` use-case port.

use std::future::Future;
use std::pin::Pin;

use crate::domain::NumericID;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct DeleteGalleryItemCommand {
    caller_id: NumericID,
    gallery_id: NumericID,
    gallery_item_id: NumericID,
}

impl DeleteGalleryItemCommand {
    #[must_use]
    pub(crate) fn caller_id(&self) -> NumericID {
        self.caller_id
    }

    #[must_use]
    pub(crate) fn gallery_id(&self) -> NumericID {
        self.gallery_id
    }

    #[must_use]
    pub(crate) fn gallery_item_id(&self) -> NumericID {
        self.gallery_item_id
    }

    #[must_use]
    pub(crate) fn new(
        caller_id: NumericID,
        gallery_id: NumericID,
        gallery_item_id: NumericID,
    ) -> Self {
        Self {
            caller_id,
            gallery_id,
            gallery_item_id,
        }
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum DeleteGalleryItemError {
    #[error("the caller is not allowed to delete items of this gallery")]
    Forbidden,
    #[error("the authenticated user does not exist")]
    NoSuchCaller,
    #[error("a gallery with this identifier does not exist")]
    NoSuchGallery,
    #[error("an item with this identifier does not exist in this gallery")]
    NoSuchItem,
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait DeleteGalleryItemUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: DeleteGalleryItemCommand,
    ) -> Pin<Box<dyn Future<Output = Result<(), DeleteGalleryItemError>> + Send + 'future>>;
}
