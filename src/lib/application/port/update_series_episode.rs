//! The `UpdateSeriesEpisode` use-case port.

use std::future::Future;
use std::pin::Pin;

use chrono::NaiveDate;

use crate::application::FieldUpdate;
use crate::domain::NumericID;
use crate::domain::model::Episode;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct UpdateSeriesEpisodeCommand {
    air_date: FieldUpdate<NaiveDate>,
    caller_id: NumericID,
    episode_index: u32,
    name: Option<String>,
    plot: Option<String>,
    season_index: u32,
    series_id: NumericID,
}

impl UpdateSeriesEpisodeCommand {
    #[must_use]
    pub(crate) fn air_date(&self) -> FieldUpdate<NaiveDate> {
        self.air_date
    }

    #[must_use]
    pub(crate) fn caller_id(&self) -> NumericID {
        self.caller_id
    }

    #[must_use]
    pub(crate) fn episode_index(&self) -> u32 {
        self.episode_index
    }

    #[must_use]
    pub(crate) fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    #[must_use]
    pub(crate) fn new(
        caller_id: NumericID,
        series_id: NumericID,
        season_index: u32,
        episode_index: u32,
        name: Option<String>,
        plot: Option<String>,
        air_date: FieldUpdate<NaiveDate>,
    ) -> Self {
        Self {
            air_date,
            caller_id,
            episode_index,
            name,
            plot,
            season_index,
            series_id,
        }
    }

    #[must_use]
    pub(crate) fn plot(&self) -> Option<&str> {
        self.plot.as_deref()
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
pub(crate) struct UpdateSeriesEpisodeResponse {
    episode: Episode,
}

impl UpdateSeriesEpisodeResponse {
    #[must_use]
    pub(crate) fn episode(&self) -> &Episode {
        &self.episode
    }

    #[must_use]
    pub(crate) fn new(episode: Episode) -> Self {
        Self { episode }
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum UpdateSeriesEpisodeError {
    #[error("the caller may not manage the library")]
    Forbidden,
    #[error("the name must not be empty")]
    InvalidName,
    #[error("the name is too long")]
    NameTooLong,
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
pub(crate) trait UpdateSeriesEpisodeUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: UpdateSeriesEpisodeCommand,
    ) -> Pin<
        Box<
            dyn Future<Output = Result<UpdateSeriesEpisodeResponse, UpdateSeriesEpisodeError>>
                + Send
                + 'future,
        >,
    >;
}
