//! The `MediaChangeSource` use-case port.

use std::future::Future;
use std::pin::Pin;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) enum MediaChange {
    Created(String),
    Removed(String),
    Renamed { from: String, to: String },
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum MediaChangeSourceError {
    #[error("the change queue overflowed")]
    Overflow,
    #[error("an unexpected or unmapped error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
    #[error("the library root watcher reported an error")]
    WatchError,
    #[error("the library root could not be watched")]
    WatchFailed,
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait MediaChangeSource: Send + Sync {
    fn changes<'future>(
        &'future self,
    ) -> Pin<Box<dyn Future<Output = Result<MediaChange, MediaChangeSourceError>> + Send + 'future>>;
}
