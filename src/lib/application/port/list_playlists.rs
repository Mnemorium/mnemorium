//! The `ListPlaylists` use-case port.

use std::future::Future;
use std::pin::Pin;

use chrono::NaiveDateTime;

use crate::domain::NumericID;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct ListPlaylistsCommand {
    caller_id: NumericID,
    is_public: Option<bool>,
    limit: Option<usize>,
    name: Option<String>,
    offset: Option<usize>,
    owner_id: Option<NumericID>,
}

impl ListPlaylistsCommand {
    #[must_use]
    pub(crate) fn caller_id(&self) -> NumericID {
        self.caller_id
    }

    #[must_use]
    pub(crate) fn is_public(&self) -> Option<bool> {
        self.is_public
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
        is_public: Option<bool>,
        owner_id: Option<NumericID>,
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> Self {
        Self {
            caller_id,
            is_public,
            limit,
            name,
            offset,
            owner_id,
        }
    }

    #[must_use]
    pub(crate) fn offset(&self) -> Option<usize> {
        self.offset
    }

    #[must_use]
    pub(crate) fn owner_id(&self) -> Option<NumericID> {
        self.owner_id
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct ListPlaylistsItem {
    cover_image_id: Option<NumericID>,
    created_at: NaiveDateTime,
    id: NumericID,
    is_public: bool,
    last_modified_at: NaiveDateTime,
    name: String,
    track_count: usize,
    user_id: NumericID,
}

impl ListPlaylistsItem {
    #[must_use]
    pub(crate) fn cover_image_id(&self) -> Option<NumericID> {
        self.cover_image_id
    }

    #[must_use]
    pub(crate) fn created_at(&self) -> NaiveDateTime {
        self.created_at
    }

    #[must_use]
    pub(crate) fn id(&self) -> NumericID {
        self.id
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
        id: NumericID,
        user_id: NumericID,
        name: String,
        is_public: bool,
        created_at: NaiveDateTime,
        last_modified_at: NaiveDateTime,
        track_count: usize,
        cover_image_id: Option<NumericID>,
    ) -> Self {
        Self {
            cover_image_id,
            created_at,
            id,
            is_public,
            last_modified_at,
            name,
            track_count,
            user_id,
        }
    }
    #[must_use]
    pub(crate) fn track_count(&self) -> usize {
        self.track_count
    }

    #[must_use]
    pub(crate) fn user_id(&self) -> NumericID {
        self.user_id
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct ListPlaylistsResponse {
    playlists: Vec<ListPlaylistsItem>,
    total: usize,
}

impl ListPlaylistsResponse {
    #[must_use]
    pub(crate) fn new(playlists: Vec<ListPlaylistsItem>, total: usize) -> Self {
        Self { playlists, total }
    }

    #[must_use]
    pub(crate) fn playlists(&self) -> &[ListPlaylistsItem] {
        &self.playlists
    }

    #[must_use]
    pub(crate) fn total(&self) -> usize {
        self.total
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum ListPlaylistsError {
    #[error("the authenticated user does not exist")]
    NoSuchCaller,
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait ListPlaylistsUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: ListPlaylistsCommand,
    ) -> Pin<
        Box<
            dyn Future<Output = Result<ListPlaylistsResponse, ListPlaylistsError>> + Send + 'future,
        >,
    >;
}
