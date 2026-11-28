//! Port reporting the media type of a file from its content.
//!
//! The port owns no policy: it answers what the content is and nothing else.
//! The caller owns the supported set and decides what an unsupported file
//! means, so two callers with different accept-lists can share it.

use std::future::Future;
use std::path::Path;

use crate::domain::port::ContentTypeSnifferError;

#[cfg_attr(test, mockall::automock)]
pub(crate) trait ContentTypeSniffer: Send + Sync {
    fn sniff(
        &self,
        path: &Path,
    ) -> impl Future<Output = Result<Option<String>, ContentTypeSnifferError>> + Send;
}
