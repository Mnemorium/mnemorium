//! The `GetMovie` use-case port.

use std::future::Future;
use std::pin::Pin;

use chrono::NaiveDate;

use crate::domain::NumericID;
use crate::domain::model::Video;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct GetMovieCommand {
    caller_id: NumericID,
    movie_id: NumericID,
}

impl GetMovieCommand {
    #[must_use]
    pub(crate) fn caller_id(&self) -> NumericID {
        self.caller_id
    }

    #[must_use]
    pub(crate) fn movie_id(&self) -> NumericID {
        self.movie_id
    }

    #[must_use]
    pub(crate) fn new(caller_id: NumericID, movie_id: NumericID) -> Self {
        Self {
            caller_id,
            movie_id,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub(crate) struct GetMovieResponse {
    country_of_origin: Option<String>,
    cover_image_id: Option<NumericID>,
    genre_ids: Vec<String>,
    id: NumericID,
    name: String,
    plot: String,
    release_date: Option<NaiveDate>,
    video: Video,
}

impl GetMovieResponse {
    #[must_use]
    pub(crate) fn country_of_origin(&self) -> Option<&str> {
        self.country_of_origin.as_deref()
    }

    #[must_use]
    pub(crate) fn cover_image_id(&self) -> Option<NumericID> {
        self.cover_image_id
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
        release_date: Option<NaiveDate>,
        genre_ids: Vec<String>,
        cover_image_id: Option<NumericID>,
        video: Video,
    ) -> Self {
        Self {
            country_of_origin,
            cover_image_id,
            genre_ids,
            id,
            name,
            plot,
            release_date,
            video,
        }
    }

    #[must_use]
    pub(crate) fn plot(&self) -> &str {
        &self.plot
    }

    #[must_use]
    pub(crate) fn release_date(&self) -> Option<NaiveDate> {
        self.release_date
    }

    #[must_use]
    pub(crate) fn video(&self) -> &Video {
        &self.video
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum GetMovieError {
    #[error("the authenticated user does not exist")]
    NoSuchCaller,
    #[error("a film with this identifier does not exist")]
    NoSuchMovie,
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait GetMovieUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: GetMovieCommand,
    ) -> Pin<Box<dyn Future<Output = Result<GetMovieResponse, GetMovieError>> + Send + 'future>>;
}
