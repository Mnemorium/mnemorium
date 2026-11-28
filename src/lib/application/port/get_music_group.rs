//! The `GetMusicGroup` use-case port.

use std::future::Future;
use std::pin::Pin;

use crate::domain::NumericID;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct GetMusicGroupCommand {
    caller_id: NumericID,
    group_id: NumericID,
}

impl GetMusicGroupCommand {
    #[must_use]
    pub(crate) fn caller_id(&self) -> NumericID {
        self.caller_id
    }

    #[must_use]
    pub(crate) fn group_id(&self) -> NumericID {
        self.group_id
    }

    #[must_use]
    pub(crate) fn new(caller_id: NumericID, group_id: NumericID) -> Self {
        Self {
            caller_id,
            group_id,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct GetMusicGroupResponse {
    cover_image_id: Option<NumericID>,
    group_id: NumericID,
    name: String,
}

impl GetMusicGroupResponse {
    #[must_use]
    pub(crate) fn cover_image_id(&self) -> Option<NumericID> {
        self.cover_image_id
    }

    #[must_use]
    pub(crate) fn group_id(&self) -> NumericID {
        self.group_id
    }

    #[must_use]
    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    #[must_use]
    pub(crate) fn new(
        name: String,
        group_id: NumericID,
        cover_image_id: Option<NumericID>,
    ) -> Self {
        Self {
            cover_image_id,
            group_id,
            name,
        }
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum GetMusicGroupError {
    #[error("the authenticated user does not exist")]
    NoSuchCaller,
    #[error("a music group with this identifier does not exist")]
    NoSuchGroup,
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait GetMusicGroupUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: GetMusicGroupCommand,
    ) -> Pin<
        Box<
            dyn Future<Output = Result<GetMusicGroupResponse, GetMusicGroupError>> + Send + 'future,
        >,
    >;
}
