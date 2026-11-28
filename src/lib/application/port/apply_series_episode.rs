//! The `ApplySeriesEpisode` use-case port.

use std::future::Future;
use std::pin::Pin;

use crate::domain::NumericID;
use crate::domain::model::{Episode, ExternalRef};

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct ApplySeriesEpisodeCommand {
    caller_id: NumericID,
    episode_index: u32,
    reference: ExternalRef,
    season_index: u32,
    series_id: NumericID,
}

impl ApplySeriesEpisodeCommand {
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
        reference: ExternalRef,
    ) -> Self {
        Self {
            caller_id,
            episode_index,
            reference,
            season_index,
            series_id,
        }
    }

    #[must_use]
    pub(crate) fn reference(&self) -> &ExternalRef {
        &self.reference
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
pub(crate) struct ApplySeriesEpisodeResponse {
    episode: Episode,
    episode_index: u32,
    season_index: u32,
    series_id: NumericID,
}

impl ApplySeriesEpisodeResponse {
    #[must_use]
    pub(crate) fn episode(&self) -> &Episode {
        &self.episode
    }

    #[must_use]
    pub(crate) fn new(
        series_id: NumericID,
        season_index: u32,
        episode_index: u32,
        episode: Episode,
    ) -> Self {
        Self {
            episode,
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

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum ApplySeriesEpisodeError {
    #[error("the applied metadata conflicts with the stored catalogue")]
    Conflict,
    #[error("the caller may not manage the library")]
    Forbidden,
    #[error("the provider reports a work that cannot be applied to the episode")]
    InvalidReference,
    #[error("the authenticated user does not exist")]
    NoSuchCaller,
    #[error("an episode with this index does not exist in the season")]
    NoSuchEpisode,
    #[error("a season with this index does not exist in the show")]
    NoSuchSeason,
    #[error("a show with this identifier does not exist")]
    NoSuchSeries,
    #[error("the provider reports another episode position")]
    PositionMismatch,
    #[error("the video metadata provider failed")]
    ProviderFailure,
    #[error("no video metadata provider is configured")]
    ProviderUnavailable,
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
    #[error("the video metadata provider does not know the reference")]
    UnknownReference,
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait ApplySeriesEpisodeUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: ApplySeriesEpisodeCommand,
    ) -> Pin<
        Box<
            dyn Future<Output = Result<ApplySeriesEpisodeResponse, ApplySeriesEpisodeError>>
                + Send
                + 'future,
        >,
    >;
}
