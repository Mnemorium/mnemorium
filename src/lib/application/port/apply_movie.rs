//! The `ApplyMovie` use-case port.

use std::future::Future;
use std::pin::Pin;

use crate::domain::NumericID;
use crate::domain::model::{ExternalRef, Movie};

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct ApplyMovieCommand {
    caller_id: NumericID,
    movie_id: NumericID,
    reference: ExternalRef,
}

impl ApplyMovieCommand {
    #[must_use]
    pub(crate) fn caller_id(&self) -> NumericID {
        self.caller_id
    }

    #[must_use]
    pub(crate) fn movie_id(&self) -> NumericID {
        self.movie_id
    }

    #[must_use]
    pub(crate) fn new(caller_id: NumericID, movie_id: NumericID, reference: ExternalRef) -> Self {
        Self {
            caller_id,
            movie_id,
            reference,
        }
    }

    #[must_use]
    pub(crate) fn reference(&self) -> &ExternalRef {
        &self.reference
    }
}

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub(crate) struct ApplyMovieResponse {
    movie: Movie,
}

impl ApplyMovieResponse {
    #[must_use]
    pub(crate) fn movie(&self) -> &Movie {
        &self.movie
    }

    #[must_use]
    pub(crate) fn new(movie: Movie) -> Self {
        Self { movie }
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum ApplyMovieError {
    #[error("the applied metadata conflicts with the stored catalogue")]
    Conflict,
    #[error("the caller may not manage the library")]
    Forbidden,
    #[error("the provider reports a work that cannot be applied to a film")]
    InvalidReference,
    #[error("the authenticated user does not exist")]
    NoSuchCaller,
    #[error("a film with this identifier does not exist")]
    NoSuchMovie,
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
pub(crate) trait ApplyMovieUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: ApplyMovieCommand,
    ) -> Pin<Box<dyn Future<Output = Result<ApplyMovieResponse, ApplyMovieError>> + Send + 'future>>;
}
