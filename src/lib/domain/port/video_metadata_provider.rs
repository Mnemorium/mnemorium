//! The `VideoMetadataProvider` port.

use std::future::Future;

use crate::domain::model::{Candidate, MediaMetadata, MediaQuery, Target};
use crate::domain::port::ExternalServiceError;

#[cfg_attr(test, mockall::automock)]
pub(crate) trait VideoMetadataProvider: Send + Sync {
    fn lookup(
        &self,
        target: &Target,
    ) -> impl Future<Output = Result<Option<MediaMetadata>, ExternalServiceError>> + Send;

    fn search(
        &self,
        query: &MediaQuery,
    ) -> impl Future<Output = Result<Vec<Candidate>, ExternalServiceError>> + Send;
}
