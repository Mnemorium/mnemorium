//! The `UpdateSeriesSeason` use-case port.

use std::future::Future;
use std::pin::Pin;

use crate::application::FieldUpdate;
use crate::domain::NumericID;
use crate::domain::model::Season;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct UpdateSeriesSeasonCommand {
    caller_id: NumericID,
    cover_image_id: FieldUpdate<NumericID>,
    name: FieldUpdate<String>,
    season_index: u32,
    series_id: NumericID,
}

impl UpdateSeriesSeasonCommand {
    #[must_use]
    pub(crate) fn caller_id(&self) -> NumericID {
        self.caller_id
    }

    #[must_use]
    pub(crate) fn cover_image_id(&self) -> FieldUpdate<NumericID> {
        self.cover_image_id
    }

    #[must_use]
    pub(crate) fn name(&self) -> FieldUpdate<String> {
        self.name.clone()
    }

    #[must_use]
    pub(crate) fn new(
        caller_id: NumericID,
        series_id: NumericID,
        season_index: u32,
        name: FieldUpdate<String>,
        cover_image_id: FieldUpdate<NumericID>,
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
pub(crate) struct UpdateSeriesSeasonResponse {
    season: Season,
}

impl UpdateSeriesSeasonResponse {
    #[must_use]
    pub(crate) fn new(season: Season) -> Self {
        Self { season }
    }

    #[must_use]
    pub(crate) fn season(&self) -> &Season {
        &self.season
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum UpdateSeriesSeasonError {
    #[error("the season cannot be updated")]
    Conflict,
    #[error("the caller may not manage the library")]
    Forbidden,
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
pub(crate) trait UpdateSeriesSeasonUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: UpdateSeriesSeasonCommand,
    ) -> Pin<
        Box<
            dyn Future<Output = Result<UpdateSeriesSeasonResponse, UpdateSeriesSeasonError>>
                + Send
                + 'future,
        >,
    >;
}
