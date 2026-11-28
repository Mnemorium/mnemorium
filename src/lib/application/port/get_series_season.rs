//! The `GetSeriesSeason` use-case port.

use std::future::Future;
use std::pin::Pin;

use crate::domain::NumericID;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct GetSeriesSeasonCommand {
    caller_id: NumericID,
    season_index: u32,
    series_id: NumericID,
}

impl GetSeriesSeasonCommand {
    #[must_use]
    pub(crate) fn caller_id(&self) -> NumericID {
        self.caller_id
    }

    #[must_use]
    pub(crate) fn new(caller_id: NumericID, series_id: NumericID, season_index: u32) -> Self {
        Self {
            caller_id,
            season_index,
            series_id,
        }
    }

    #[must_use]
    pub(crate) fn season_index(&self) -> u32 {
        self.season_index
    }

    #[must_use]
    pub(crate) fn series_id(&self) -> NumericID {
        self.series_id
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct GetSeriesSeasonResponse {
    cover_image_id: Option<NumericID>,
    episode_count: usize,
    index: u32,
    name: Option<String>,
    series_id: NumericID,
}

impl GetSeriesSeasonResponse {
    #[must_use]
    pub(crate) fn cover_image_id(&self) -> Option<NumericID> {
        self.cover_image_id
    }

    #[must_use]
    pub(crate) fn episode_count(&self) -> usize {
        self.episode_count
    }

    #[must_use]
    pub(crate) fn index(&self) -> u32 {
        self.index
    }

    #[must_use]
    pub(crate) fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    #[must_use]
    pub(crate) fn new(
        series_id: NumericID,
        index: u32,
        name: Option<String>,
        episode_count: usize,
        cover_image_id: Option<NumericID>,
    ) -> Self {
        Self {
            cover_image_id,
            episode_count,
            index,
            name,
            series_id,
        }
    }

    #[must_use]
    pub(crate) fn series_id(&self) -> NumericID {
        self.series_id
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum GetSeriesSeasonError {
    #[error("the authenticated user does not exist")]
    NoSuchCaller,
    #[error("a season with this index does not exist in the show")]
    NoSuchSeason,
    #[error("a show with this identifier does not exist")]
    NoSuchSeries,
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait GetSeriesSeasonUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: GetSeriesSeasonCommand,
    ) -> Pin<
        Box<
            dyn Future<Output = Result<GetSeriesSeasonResponse, GetSeriesSeasonError>>
                + Send
                + 'future,
        >,
    >;
}
