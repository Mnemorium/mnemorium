//! The `PutSeriesEpisode` use-case port.

use std::future::Future;
use std::pin::Pin;

use chrono::NaiveDate;

use crate::domain::NumericID;
use crate::domain::model::Episode;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct PutSeriesEpisodeCommand {
    air_date: Option<NaiveDate>,
    caller_id: NumericID,
    episode_index: u32,
    name: String,
    plot: Option<String>,
    season_index: u32,
    series_id: NumericID,
    video_id: NumericID,
}

impl PutSeriesEpisodeCommand {
    #[must_use]
    pub(crate) fn air_date(&self) -> Option<NaiveDate> {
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
    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    #[must_use]
    pub(crate) fn new(
        caller_id: NumericID,
        series_id: NumericID,
        season_index: u32,
        episode_index: u32,
        video_id: NumericID,
        name: String,
        plot: Option<String>,
        air_date: Option<NaiveDate>,
    ) -> Self {
        Self {
            air_date,
            caller_id,
            episode_index,
            name,
            plot,
            season_index,
            series_id,
            video_id,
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

    #[must_use]
    pub(crate) fn video_id(&self) -> NumericID {
        self.video_id
    }
}

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub(crate) struct PutSeriesEpisodeResponse {
    created: bool,
    episode: Episode,
}

impl PutSeriesEpisodeResponse {
    #[must_use]
    pub(crate) fn created(&self) -> bool {
        self.created
    }

    #[must_use]
    pub(crate) fn episode(&self) -> &Episode {
        &self.episode
    }

    #[must_use]
    pub(crate) fn new(episode: Episode, created: bool) -> Self {
        Self { created, episode }
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum PutSeriesEpisodeError {
    #[error("the episode cannot be written")]
    Conflict,
    #[error("the caller may not manage the library")]
    Forbidden,
    #[error("the name must not be empty")]
    InvalidName,
    #[error("the name is too long")]
    NameTooLong,
    #[error("the authenticated user does not exist")]
    NoSuchCaller,
    #[error("a season with this index does not exist in the show")]
    NoSuchSeason,
    #[error("a show with this identifier does not exist")]
    NoSuchSeries,
    #[error("a video with this identifier does not exist")]
    NoSuchVideo,
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait PutSeriesEpisodeUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: PutSeriesEpisodeCommand,
    ) -> Pin<
        Box<
            dyn Future<Output = Result<PutSeriesEpisodeResponse, PutSeriesEpisodeError>>
                + Send
                + 'future,
        >,
    >;
}
