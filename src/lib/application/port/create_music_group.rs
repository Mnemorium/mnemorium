//! The `CreateMusicGroup` use-case port.

use std::future::Future;
use std::pin::Pin;

use crate::domain::NumericID;
use crate::domain::model::MusicGroup;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct CreateMusicGroupCommand {
    caller_id: NumericID,
    cover_image_id: Option<NumericID>,
    name: String,
}

impl CreateMusicGroupCommand {
    #[must_use]
    pub(crate) fn caller_id(&self) -> NumericID {
        self.caller_id
    }

    #[must_use]
    pub(crate) fn cover_image_id(&self) -> Option<NumericID> {
        self.cover_image_id
    }

    #[must_use]
    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    #[must_use]
    pub(crate) fn new(
        caller_id: NumericID,
        name: String,
        cover_image_id: Option<NumericID>,
    ) -> Self {
        Self {
            caller_id,
            cover_image_id,
            name,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct CreateMusicGroupResponse {
    group: MusicGroup,
}

impl CreateMusicGroupResponse {
    #[must_use]
    pub(crate) fn group(&self) -> &MusicGroup {
        &self.group
    }

    #[must_use]
    pub(crate) fn new(group: MusicGroup) -> Self {
        Self { group }
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum CreateMusicGroupError {
    #[error("the caller may not manage the library")]
    Forbidden,
    #[error("the cover image is not a library image")]
    InvalidCover,
    #[error("the name must not be empty")]
    InvalidName,
    #[error("a music group with this name already exists")]
    NameAlreadyExists,
    #[error("the name is too long")]
    NameTooLong,
    #[error("the authenticated user does not exist")]
    NoSuchCaller,
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait CreateMusicGroupUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: CreateMusicGroupCommand,
    ) -> Pin<
        Box<
            dyn Future<Output = Result<CreateMusicGroupResponse, CreateMusicGroupError>>
                + Send
                + 'future,
        >,
    >;
}
