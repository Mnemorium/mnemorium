//! The `ListMusicGroups` use-case port.

use std::future::Future;
use std::pin::Pin;

use crate::domain::NumericID;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct ListMusicGroupsCommand {
    caller_id: NumericID,
    limit: Option<usize>,
    name: Option<String>,
    offset: Option<usize>,
}

impl ListMusicGroupsCommand {
    #[must_use]
    pub(crate) fn caller_id(&self) -> NumericID {
        self.caller_id
    }

    #[must_use]
    pub(crate) fn limit(&self) -> Option<usize> {
        self.limit
    }

    #[must_use]
    pub(crate) fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    #[must_use]
    pub(crate) fn new(
        caller_id: NumericID,
        name: Option<String>,
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> Self {
        Self {
            caller_id,
            limit,
            name,
            offset,
        }
    }

    #[must_use]
    pub(crate) fn offset(&self) -> Option<usize> {
        self.offset
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct ListMusicGroupsItem {
    cover_image_id: Option<NumericID>,
    group_id: NumericID,
    name: String,
}

impl ListMusicGroupsItem {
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
        group_id: NumericID,
        name: String,
        cover_image_id: Option<NumericID>,
    ) -> Self {
        Self {
            cover_image_id,
            group_id,
            name,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct ListMusicGroupsResponse {
    groups: Vec<ListMusicGroupsItem>,
    total: usize,
}

impl ListMusicGroupsResponse {
    #[must_use]
    pub(crate) fn groups(&self) -> &[ListMusicGroupsItem] {
        &self.groups
    }

    #[must_use]
    pub(crate) fn new(groups: Vec<ListMusicGroupsItem>, total: usize) -> Self {
        Self { groups, total }
    }

    #[must_use]
    pub(crate) fn total(&self) -> usize {
        self.total
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum ListMusicGroupsError {
    #[error("the authenticated user does not exist")]
    NoSuchCaller,
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait ListMusicGroupsUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: ListMusicGroupsCommand,
    ) -> Pin<
        Box<
            dyn Future<Output = Result<ListMusicGroupsResponse, ListMusicGroupsError>>
                + Send
                + 'future,
        >,
    >;
}
