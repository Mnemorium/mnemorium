//! The `UpdateSeries` use-case port.

use std::future::Future;
use std::pin::Pin;

use chrono::NaiveDate;

use crate::application::FieldUpdate;
use crate::domain::NumericID;
use crate::domain::model::Series;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct UpdateSeriesCommand {
    caller_id: NumericID,
    country_of_origin: FieldUpdate<String>,
    cover_image_id: FieldUpdate<NumericID>,
    first_air_date: FieldUpdate<NaiveDate>,
    genres: Option<Vec<String>>,
    name: Option<String>,
    plot: Option<String>,
    series_id: NumericID,
}

impl UpdateSeriesCommand {
    #[must_use]
    pub(crate) fn caller_id(&self) -> NumericID {
        self.caller_id
    }

    #[must_use]
    pub(crate) fn country_of_origin(&self) -> &FieldUpdate<String> {
        &self.country_of_origin
    }

    #[must_use]
    pub(crate) fn cover_image_id(&self) -> FieldUpdate<NumericID> {
        self.cover_image_id
    }

    #[must_use]
    pub(crate) fn first_air_date(&self) -> FieldUpdate<NaiveDate> {
        self.first_air_date
    }

    #[must_use]
    pub(crate) fn genres(&self) -> Option<&[String]> {
        self.genres.as_deref()
    }

    #[must_use]
    pub(crate) fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    #[must_use]
    pub(crate) fn new(
        caller_id: NumericID,
        series_id: NumericID,
        name: Option<String>,
        plot: Option<String>,
        country_of_origin: FieldUpdate<String>,
        first_air_date: FieldUpdate<NaiveDate>,
        genres: Option<Vec<String>>,
        cover_image_id: FieldUpdate<NumericID>,
    ) -> Self {
        Self {
            caller_id,
            country_of_origin,
            cover_image_id,
            first_air_date,
            genres,
            name,
            plot,
            series_id,
        }
    }

    #[must_use]
    pub(crate) fn plot(&self) -> Option<&str> {
        self.plot.as_deref()
    }

    #[must_use]
    pub(crate) fn series_id(&self) -> NumericID {
        self.series_id
    }
}

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub(crate) struct UpdateSeriesResponse {
    series: Series,
}

impl UpdateSeriesResponse {
    #[must_use]
    pub(crate) fn new(series: Series) -> Self {
        Self { series }
    }

    #[must_use]
    pub(crate) fn series(&self) -> &Series {
        &self.series
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum UpdateSeriesError {
    #[error("the show cannot be updated")]
    Conflict,
    #[error("the caller may not manage the library")]
    Forbidden,
    #[error("the country of origin must be an ISO 3166-1 alpha-2 code")]
    InvalidCountry,
    #[error("a genre identifier must not be empty")]
    InvalidGenre,
    #[error("the name must not be empty")]
    InvalidName,
    #[error("the name is too long")]
    NameTooLong,
    #[error("the authenticated user does not exist")]
    NoSuchCaller,
    #[error("a show with this identifier does not exist")]
    NoSuchSeries,
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait UpdateSeriesUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: UpdateSeriesCommand,
    ) -> Pin<
        Box<dyn Future<Output = Result<UpdateSeriesResponse, UpdateSeriesError>> + Send + 'future>,
    >;
}
