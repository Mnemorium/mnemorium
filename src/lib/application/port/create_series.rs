//! The `CreateSeries` use-case port.

use std::future::Future;
use std::pin::Pin;

use chrono::NaiveDate;

use crate::domain::NumericID;
use crate::domain::model::Series;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct CreateSeriesCommand {
    caller_id: NumericID,
    country_of_origin: Option<String>,
    cover_image_id: Option<NumericID>,
    first_air_date: Option<NaiveDate>,
    genres: Vec<String>,
    name: String,
    plot: Option<String>,
}

impl CreateSeriesCommand {
    #[must_use]
    pub(crate) fn caller_id(&self) -> NumericID {
        self.caller_id
    }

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
    pub(crate) fn genres(&self) -> &[String] {
        &self.genres
    }

    #[must_use]
    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    #[must_use]
    pub(crate) fn new(
        caller_id: NumericID,
        name: String,
        plot: Option<String>,
        country_of_origin: Option<String>,
        first_air_date: Option<NaiveDate>,
        genres: Vec<String>,
        cover_image_id: Option<NumericID>,
    ) -> Self {
        Self {
            caller_id,
            country_of_origin,
            cover_image_id,
            first_air_date,
            genres,
            name,
            plot,
        }
    }

    #[must_use]
    pub(crate) fn plot(&self) -> Option<&str> {
        self.plot.as_deref()
    }
}

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub(crate) struct CreateSeriesResponse {
    series: Series,
}

impl CreateSeriesResponse {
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
pub(crate) enum CreateSeriesError {
    #[error("the show cannot be created")]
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
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait CreateSeriesUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: CreateSeriesCommand,
    ) -> Pin<
        Box<dyn Future<Output = Result<CreateSeriesResponse, CreateSeriesError>> + Send + 'future>,
    >;
}
