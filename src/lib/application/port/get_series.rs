//! The `GetSeries` use-case port.

use std::future::Future;
use std::pin::Pin;

use chrono::NaiveDate;

use crate::domain::NumericID;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct GetSeriesCommand {
    caller_id: NumericID,
    series_id: NumericID,
}

impl GetSeriesCommand {
    #[must_use]
    pub(crate) fn caller_id(&self) -> NumericID {
        self.caller_id
    }

    #[must_use]
    pub(crate) fn new(caller_id: NumericID, series_id: NumericID) -> Self {
        Self {
            caller_id,
            series_id,
        }
    }

    #[must_use]
    pub(crate) fn series_id(&self) -> NumericID {
        self.series_id
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct GetSeriesSeasonItem {
    cover_image_id: Option<NumericID>,
    episode_count: usize,
    index: u32,
    name: Option<String>,
}

impl GetSeriesSeasonItem {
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
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct GetSeriesResponse {
    country_of_origin: Option<String>,
    cover_image_id: Option<NumericID>,
    first_air_date: Option<NaiveDate>,
    genre_ids: Vec<String>,
    id: NumericID,
    name: String,
    plot: String,
    seasons: Vec<GetSeriesSeasonItem>,
}

impl GetSeriesResponse {
    #[must_use]
    pub(crate) fn country_of_origin(&self) -> Option<&str> {
        self.country_of_origin.as_deref()
    }

    #[must_use]
    pub(crate) fn cover_image_id(&self) -> Option<NumericID> {
        self.cover_image_id
    }

    #[must_use]
    pub(crate) fn first_air_date(&self) -> Option<NaiveDate> {
        self.first_air_date
    }

    #[must_use]
    pub(crate) fn genre_ids(&self) -> &[String] {
        &self.genre_ids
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
    pub(crate) fn new(
        id: NumericID,
        name: String,
        plot: String,
        country_of_origin: Option<String>,
        first_air_date: Option<NaiveDate>,
        genre_ids: Vec<String>,
        cover_image_id: Option<NumericID>,
        seasons: Vec<GetSeriesSeasonItem>,
    ) -> Self {
        Self {
            country_of_origin,
            cover_image_id,
            first_air_date,
            genre_ids,
            id,
            name,
            plot,
            seasons,
        }
    }

    #[must_use]
    pub(crate) fn plot(&self) -> &str {
        &self.plot
    }

    #[must_use]
    pub(crate) fn seasons(&self) -> &[GetSeriesSeasonItem] {
        &self.seasons
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum GetSeriesError {
    #[error("the authenticated user does not exist")]
    NoSuchCaller,
    #[error("a show with this identifier does not exist")]
    NoSuchSeries,
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait GetSeriesUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: GetSeriesCommand,
    ) -> Pin<Box<dyn Future<Output = Result<GetSeriesResponse, GetSeriesError>> + Send + 'future>>;
}
