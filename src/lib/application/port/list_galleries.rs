//! The `ListGalleries` use-case port.

use std::future::Future;
use std::pin::Pin;

use chrono::NaiveDateTime;

use crate::domain::NumericID;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct ListGalleriesCommand {
    caller_id: NumericID,
    is_public: Option<bool>,
    limit: Option<usize>,
    name: Option<String>,
    offset: Option<usize>,
    owner_id: Option<NumericID>,
}

impl ListGalleriesCommand {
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
pub(crate) struct ListGalleriesItem {
    created_at: NaiveDateTime,
    gallery_id: NumericID,
    is_public: bool,
    item_count: usize,
    last_modified_at: NaiveDateTime,
    name: String,
    user_id: Option<NumericID>,
}

impl ListGalleriesItem {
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
    pub(crate) fn item_count(&self) -> usize {
        self.item_count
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
        user_id: Option<NumericID>,
        name: String,
        is_public: bool,
        created_at: NaiveDateTime,
        last_modified_at: NaiveDateTime,
        item_count: usize,
    ) -> Self {
        Self {
            created_at,
            gallery_id,
            is_public,
            item_count,
            last_modified_at,
            name,
            user_id,
        }
    }

    #[must_use]
    pub(crate) fn user_id(&self) -> Option<NumericID> {
        self.user_id
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct ListGalleriesResponse {
    galleries: Vec<ListGalleriesItem>,
    total: usize,
}

impl ListGalleriesResponse {
    #[must_use]
    pub(crate) fn galleries(&self) -> &[ListGalleriesItem] {
        &self.galleries
    }

    #[must_use]
    pub(crate) fn new(galleries: Vec<ListGalleriesItem>, total: usize) -> Self {
        Self { galleries, total }
    }

    #[must_use]
    pub(crate) fn total(&self) -> usize {
        self.total
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum ListGalleriesError {
    #[error("the authenticated user does not exist")]
    NoSuchCaller,
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait ListGalleriesUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: ListGalleriesCommand,
    ) -> Pin<
        Box<
            dyn Future<Output = Result<ListGalleriesResponse, ListGalleriesError>> + Send + 'future,
        >,
    >;
}
