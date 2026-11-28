//! The `MusicMetadataProvider` port.

use std::future::Future;

use crate::domain::model::{MusicCandidate, MusicMetadata, MusicQuery, MusicTarget, ProviderId};
use crate::domain::port::ExternalServiceError;

#[cfg_attr(test, mockall::automock)]
pub(crate) trait MusicMetadataProvider: Send + Sync {
    fn lookup(
        &self,
        target: &MusicTarget,
    ) -> impl Future<Output = Result<Option<MusicMetadata>, ExternalServiceError>> + Send;

    fn provider(&self) -> ProviderId;

    fn search(
        &self,
        query: &MusicQuery,
    ) -> impl Future<Output = Result<Vec<MusicCandidate>, ExternalServiceError>> + Send;
}
