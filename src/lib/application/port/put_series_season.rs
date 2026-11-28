//! The `PutSeriesSeason` use-case port.

use std::future::Future;
use std::pin::Pin;

use crate::domain::NumericID;
use crate::domain::model::Season;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct PutSeriesSeasonCommand {
    caller_id: NumericID,
    cover_image_id: Option<NumericID>,
    name: Option<String>,
    season_index: u32,
    series_id: NumericID,
}

impl PutSeriesSeasonCommand {
    #[must_use]
    pub(crate) fn caller_id(&self) -> NumericID {
        self.caller_id
    }

    #[must_use]
    pub(crate) fn cover_image_id(&self) -> Option<NumericID> {
        self.cover_image_id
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
        name: Option<String>,
        cover_image_id: Option<NumericID>,
    ) -> Self {
        Self {
            caller_id,
            cover_image_id,
            name,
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
pub(crate) struct PutSeriesSeasonResponse {
    created: bool,
    season: Season,
}

impl PutSeriesSeasonResponse {
    #[must_use]
    pub(crate) fn created(&self) -> bool {
        self.created
    }

    #[must_use]
    pub(crate) fn new(season: Season, created: bool) -> Self {
        Self { created, season }
    }

    #[must_use]
    pub(crate) fn season(&self) -> &Season {
        &self.season
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum PutSeriesSeasonError {
    #[error("the season cannot be written")]
    Conflict,
    #[error("the caller may not manage the library")]
    Forbidden,
    #[error("the authenticated user does not exist")]
    NoSuchCaller,
    #[error("a show with this identifier does not exist")]
    NoSuchSeries,
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait PutSeriesSeasonUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: PutSeriesSeasonCommand,
    ) -> Pin<
        Box<
            dyn Future<Output = Result<PutSeriesSeasonResponse, PutSeriesSeasonError>>
                + Send
                + 'future,
        >,
    >;
}
