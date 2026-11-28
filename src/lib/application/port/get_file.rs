//! The `GetFile` use-case port.

use std::future::Future;
use std::pin::Pin;

use chrono::{NaiveDate, NaiveDateTime};

use crate::domain::NumericID;
use crate::domain::model::Origin;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct GetFileCommand {
    caller_id: NumericID,
    file_id: NumericID,
}

impl GetFileCommand {
    #[must_use]
    pub(crate) fn caller_id(&self) -> NumericID {
        self.caller_id
    }

    #[must_use]
    pub(crate) fn file_id(&self) -> NumericID {
        self.file_id
    }

    #[must_use]
    pub(crate) fn new(caller_id: NumericID, file_id: NumericID) -> Self {
        Self { caller_id, file_id }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct GetFileResponse {
    audio_id: Option<NumericID>,
    id: NumericID,
    image_id: Option<NumericID>,
    is_public: bool,
    mime_type_id: String,
    modified_at: NaiveDateTime,
    origin: Origin,
    owner_id: NumericID,
    path: String,
    size_bytes: i64,
    uploaded_at: NaiveDate,
    video_id: Option<NumericID>,
}

impl GetFileResponse {
    #[must_use]
    pub(crate) fn audio_id(&self) -> Option<NumericID> {
        self.audio_id
    }

    #[must_use]
    pub(crate) fn id(&self) -> NumericID {
        self.id
    }

    #[must_use]
    pub(crate) fn image_id(&self) -> Option<NumericID> {
        self.image_id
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
    pub(crate) fn new(
        id: NumericID,
        path: String,
        mime_type_id: String,
        size_bytes: i64,
        uploaded_at: NaiveDate,
        modified_at: NaiveDateTime,
        origin: Origin,
        is_public: bool,
        owner_id: NumericID,
        image_id: Option<NumericID>,
        audio_id: Option<NumericID>,
        video_id: Option<NumericID>,
    ) -> Self {
        Self {
            audio_id,
            id,
            image_id,
            is_public,
            mime_type_id,
            modified_at,
            origin,
            owner_id,
            path,
            size_bytes,
            uploaded_at,
            video_id,
        }
    }

    #[must_use]
    pub(crate) fn origin(&self) -> Origin {
        self.origin
    }

    #[must_use]
    pub(crate) fn owner_id(&self) -> NumericID {
        self.owner_id
    }

    #[must_use]
    pub(crate) fn path(&self) -> &str {
        &self.path
    }

    #[must_use]
    pub(crate) fn size_bytes(&self) -> i64 {
        self.size_bytes
    }

    #[must_use]
    pub(crate) fn uploaded_at(&self) -> NaiveDate {
        self.uploaded_at
    }

    #[must_use]
    pub(crate) fn video_id(&self) -> Option<NumericID> {
        self.video_id
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum GetFileError {
    #[error("the caller does not exist")]
    NoSuchCaller,
    #[error("the file does not exist")]
    NoSuchFile,
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait GetFileUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: GetFileCommand,
    ) -> Pin<Box<dyn Future<Output = Result<GetFileResponse, GetFileError>> + Send + 'future>>;
}
