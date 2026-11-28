//! The `ApplySeries` use-case port.

use std::future::Future;
use std::pin::Pin;

use crate::domain::NumericID;
use crate::domain::model::{ExternalRef, Series};

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct ApplySeriesCommand {
    caller_id: NumericID,
    reference: ExternalRef,
    series_id: NumericID,
}

impl ApplySeriesCommand {
    #[must_use]
    pub(crate) fn caller_id(&self) -> NumericID {
        self.caller_id
    }

    #[must_use]
    pub(crate) fn new(caller_id: NumericID, series_id: NumericID, reference: ExternalRef) -> Self {
        Self {
            caller_id,
            reference,
            series_id,
        }
    }

    #[must_use]
    pub(crate) fn reference(&self) -> &ExternalRef {
        &self.reference
    }

    #[must_use]
    pub(crate) fn series_id(&self) -> NumericID {
        self.series_id
    }
}

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub(crate) struct ApplySeriesResponse {
    series: Series,
}

impl ApplySeriesResponse {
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
pub(crate) enum ApplySeriesError {
    #[error("the applied metadata conflicts with the stored catalogue")]
    Conflict,
    #[error("the caller may not manage the library")]
    Forbidden,
    #[error("the provider reports a work that cannot be applied to a show")]
    InvalidReference,
    #[error("the authenticated user does not exist")]
    NoSuchCaller,
    #[error("a show with this identifier does not exist")]
    NoSuchSeries,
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
pub(crate) trait ApplySeriesUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: ApplySeriesCommand,
    ) -> Pin<Box<dyn Future<Output = Result<ApplySeriesResponse, ApplySeriesError>> + Send + 'future>>;
}
