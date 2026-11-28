//! The `GetSeriesEpisode` use-case port.

use std::future::Future;
use std::pin::Pin;

use chrono::NaiveDate;

use crate::domain::NumericID;
use crate::domain::model::Video;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct GetSeriesEpisodeCommand {
    caller_id: NumericID,
    episode_index: u32,
    season_index: u32,
    series_id: NumericID,
}

impl GetSeriesEpisodeCommand {
    #[must_use]
    pub(crate) fn caller_id(&self) -> NumericID {
        self.caller_id
    }

    #[must_use]
    pub(crate) fn episode_index(&self) -> u32 {
        self.episode_index
    }

    #[must_use]
    pub(crate) fn new(
        caller_id: NumericID,
        series_id: NumericID,
        season_index: u32,
        episode_index: u32,
    ) -> Self {
        Self {
            caller_id,
            episode_index,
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

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub(crate) struct GetSeriesEpisodeResponse {
    air_date: Option<NaiveDate>,
    id: u32,
    name: String,
    plot: String,
    season_index: u32,
    series_id: NumericID,
    video: Video,
}

impl GetSeriesEpisodeResponse {
    #[must_use]
    pub(crate) fn air_date(&self) -> Option<NaiveDate> {
        self.air_date
    }

    #[must_use]
    pub(crate) fn id(&self) -> u32 {
        self.id
    }

    #[must_use]
    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    #[must_use]
    pub(crate) fn new(
        id: u32,
        series_id: NumericID,
        season_index: u32,
        name: String,
        plot: String,
        air_date: Option<NaiveDate>,
        video: Video,
    ) -> Self {
        Self {
            air_date,
            id,
            name,
            plot,
            season_index,
            series_id,
            video,
        }
    }

    #[must_use]
    pub(crate) fn plot(&self) -> &str {
        &self.plot
    }

    #[must_use]
    pub(crate) fn season_index(&self) -> u32 {
        self.season_index
    }

    #[must_use]
    pub(crate) fn series_id(&self) -> NumericID {
        self.series_id
    }

    #[must_use]
    pub(crate) fn video(&self) -> &Video {
        &self.video
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum GetSeriesEpisodeError {
    #[error("the authenticated user does not exist")]
    NoSuchCaller,
    #[error("an episode with this index does not exist in the season")]
    NoSuchEpisode,
    #[error("a season with this index does not exist in the show")]
    NoSuchSeason,
    #[error("a show with this identifier does not exist")]
    NoSuchSeries,
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait GetSeriesEpisodeUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: GetSeriesEpisodeCommand,
    ) -> Pin<
        Box<
            dyn Future<Output = Result<GetSeriesEpisodeResponse, GetSeriesEpisodeError>>
                + Send
                + 'future,
        >,
    >;
}
