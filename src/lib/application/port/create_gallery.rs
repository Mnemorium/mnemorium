//! The `CreateGallery` use-case port.

use std::future::Future;
use std::pin::Pin;

use chrono::NaiveDateTime;

use crate::domain::NumericID;
use crate::domain::service::MAX_NAME_LENGTH;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct CreateGalleryCommand {
    caller_id: NumericID,
    is_public: bool,
    name: String,
}

impl CreateGalleryCommand {
    #[must_use]
    pub(crate) fn caller_id(&self) -> NumericID {
        self.caller_id
    }

    #[must_use]
    pub(crate) fn is_public(&self) -> bool {
        self.is_public
    }

    #[must_use]
    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    #[must_use]
    pub(crate) fn new(caller_id: NumericID, name: String, is_public: bool) -> Self {
        Self {
            caller_id,
            is_public,
            name,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct CreateGalleryResponse {
    created_at: NaiveDateTime,
    gallery_id: NumericID,
    is_public: bool,
    last_modified_at: NaiveDateTime,
    name: String,
    user_id: NumericID,
}

impl CreateGalleryResponse {
    #[must_use]
    pub(crate) fn created_at(&self) -> NaiveDateTime {
        self.created_at
    }

    #[must_use]
    pub(crate) fn gallery_id(&self) -> NumericID {
        self.gallery_id
    }

    #[must_use]
    pub(crate) fn is_public(&self) -> bool {
        self.is_public
    }

    #[must_use]
    pub(crate) fn last_modified_at(&self) -> NaiveDateTime {
        self.last_modified_at
    }

    #[must_use]
    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    #[must_use]
    pub(crate) fn new(
        gallery_id: NumericID,
        user_id: NumericID,
        name: String,
        is_public: bool,
        created_at: NaiveDateTime,
        last_modified_at: NaiveDateTime,
    ) -> Self {
        Self {
            created_at,
            gallery_id,
            is_public,
            last_modified_at,
            name,
            user_id,
        }
    }

    #[must_use]
    pub(crate) fn user_id(&self) -> NumericID {
        self.user_id
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum CreateGalleryError {
    #[error("the caller may not create a gallery")]
    Forbidden,
    #[error("gallery name must not be empty")]
    InvalidName,
    #[error("the caller already owns a gallery with this name")]
    NameAlreadyExists,
    #[error("gallery name must be at most {MAX_NAME_LENGTH} characters long")]
    NameTooLong,
    #[error("the authenticated user does not exist")]
    NoSuchCaller,
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait CreateGalleryUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: CreateGalleryCommand,
    ) -> Pin<
        Box<
            dyn Future<Output = Result<CreateGalleryResponse, CreateGalleryError>> + Send + 'future,
        >,
    >;
}
