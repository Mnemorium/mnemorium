//! The `UpdateMusicGroup` use-case port.

use std::future::Future;
use std::pin::Pin;

use crate::application::FieldUpdate;
use crate::domain::NumericID;
use crate::domain::model::MusicGroup;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct UpdateMusicGroupCommand {
    caller_id: NumericID,
    cover_image_id: FieldUpdate<NumericID>,
    group_id: NumericID,
    name: Option<String>,
}

impl UpdateMusicGroupCommand {
    #[must_use]
    pub(crate) fn caller_id(&self) -> NumericID {
        self.caller_id
    }

    #[must_use]
    pub(crate) fn cover_image_id(&self) -> FieldUpdate<NumericID> {
        self.cover_image_id
    }

    #[must_use]
    pub(crate) fn group_id(&self) -> NumericID {
        self.group_id
    }

    #[must_use]
    pub(crate) fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    #[must_use]
    pub(crate) fn new(
        caller_id: NumericID,
        group_id: NumericID,
        name: Option<String>,
        cover_image_id: FieldUpdate<NumericID>,
    ) -> Self {
        Self {
            caller_id,
            cover_image_id,
            group_id,
            name,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct UpdateMusicGroupResponse {
    group: MusicGroup,
}

impl UpdateMusicGroupResponse {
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
pub(crate) enum UpdateMusicGroupError {
    #[error("the music group cannot be updated")]
    Conflict,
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
    #[error("a music group with this identifier does not exist")]
    NoSuchGroup,
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait UpdateMusicGroupUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: UpdateMusicGroupCommand,
    ) -> Pin<
        Box<
            dyn Future<Output = Result<UpdateMusicGroupResponse, UpdateMusicGroupError>>
                + Send
                + 'future,
        >,
    >;
}
