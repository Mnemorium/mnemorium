//! The `ListSeries` use-case port.

use std::future::Future;
use std::pin::Pin;

use crate::domain::NumericID;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct ListSeriesCommand {
    caller_id: NumericID,
    limit: Option<usize>,
    name: Option<String>,
    offset: Option<usize>,
}

impl ListSeriesCommand {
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
pub(crate) struct ListSeriesItem {
    cover_image_id: Option<NumericID>,
    id: NumericID,
    name: String,
}

impl ListSeriesItem {
    #[must_use]
    pub(crate) fn cover_image_id(&self) -> Option<NumericID> {
        self.cover_image_id
    }

    #[must_use]
    pub(crate) fn id(&self) -> NumericID {
        self.id
    }

    #[must_use]
    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    #[must_use]
    pub(crate) fn new(id: NumericID, name: String, cover_image_id: Option<NumericID>) -> Self {
        Self {
            cover_image_id,
            id,
            name,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct ListSeriesResponse {
    series: Vec<ListSeriesItem>,
    total: usize,
}

impl ListSeriesResponse {
    #[must_use]
    pub(crate) fn new(series: Vec<ListSeriesItem>, total: usize) -> Self {
        Self { series, total }
    }

    #[must_use]
    pub(crate) fn series(&self) -> &[ListSeriesItem] {
        &self.series
    }

    #[must_use]
    pub(crate) fn total(&self) -> usize {
        self.total
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum ListSeriesError {
    #[error("the authenticated user does not exist")]
    NoSuchCaller,
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait ListSeriesUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: ListSeriesCommand,
    ) -> Pin<Box<dyn Future<Output = Result<ListSeriesResponse, ListSeriesError>> + Send + 'future>>;
}
