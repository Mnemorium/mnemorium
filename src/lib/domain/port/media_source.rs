//! Read-only discovery of the files under the library root.
//!
//! Kept separate from [`crate::domain::port::FileStorage`]: that
//! port is the write path for server-owned content, while this one only reads
//! the operator's mount. Mixing traversal into the write path would give one
//! port two owners and two trust levels.

use std::future::Future;

use chrono::NaiveDateTime;

use crate::domain::port::MediaSourceError;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct MediaEntry {
    pub modified_at: NaiveDateTime,
    pub relative_path: String,
    pub size_bytes: i64,
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait MediaSource: Send + Sync {
    fn stat(
        &self,
        relative_path: &str,
    ) -> impl Future<Output = Result<Option<MediaEntry>, MediaSourceError>> + Send;

    fn walk(
        &self,
    ) -> impl Future<Output = Result<Option<Vec<MediaEntry>>, MediaSourceError>> + Send;
}
