//! The `GetAssetContent` use-case port.

use std::future::Future;
use std::pin::Pin;

use chrono::NaiveDateTime;

use crate::domain::NumericID;
use crate::domain::port::FileReader;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct GetAssetContentCommand {
    caller_id: NumericID,
    head: bool,
    if_none_match: Option<String>,
    if_range: Option<String>,
    range: Option<String>,
    target: AssetTarget,
}

impl GetAssetContentCommand {
    #[must_use]
    pub(crate) fn caller_id(&self) -> NumericID {
        self.caller_id
    }

    #[must_use]
    pub(crate) fn head(&self) -> bool {
        self.head
    }

    #[must_use]
    pub(crate) fn if_none_match(&self) -> Option<&str> {
        self.if_none_match.as_deref()
    }

    #[must_use]
    pub(crate) fn if_range(&self) -> Option<&str> {
        self.if_range.as_deref()
    }

    #[must_use]
    pub(crate) fn new(caller_id: NumericID, target: AssetTarget) -> Self {
        Self {
            caller_id,
            head: false,
            if_none_match: None,
            if_range: None,
            range: None,
            target,
        }
    }

    #[must_use]
    pub(crate) fn range(&self) -> Option<&str> {
        self.range.as_deref()
    }

    #[must_use]
    pub(crate) fn target(&self) -> AssetTarget {
        self.target
    }

    #[must_use]
    pub(crate) fn with_head(mut self, head: bool) -> Self {
        self.head = head;
        self
    }

    #[must_use]
    pub(crate) fn with_if_none_match(mut self, value: Option<String>) -> Self {
        self.if_none_match = value;
        self
    }

    #[must_use]
    pub(crate) fn with_if_range(mut self, value: Option<String>) -> Self {
        self.if_range = value;
        self
    }

    #[must_use]
    pub(crate) fn with_range(mut self, range: Option<String>) -> Self {
        self.range = range;
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) enum ContentOutcome {
    Full,
    NotModified,
    Partial,
    Unsatisfiable,
}

#[non_exhaustive]
pub(crate) struct GetAssetContentResponse {
    etag: Option<String>,
    file_name: Option<String>,
    mime_type_id: String,
    modified_at: NaiveDateTime,
    outcome: ContentOutcome,
    reader: Option<FileReader>,
    selected_range: Option<(u64, u64)>,
    size_bytes: u64,
}

impl GetAssetContentResponse {
    #[must_use]
    pub(crate) fn etag(&self) -> Option<&str> {
        self.etag.as_deref()
    }

    #[must_use]
    pub(crate) fn file_name(&self) -> Option<&str> {
        self.file_name.as_deref()
    }

    #[must_use]
    pub(crate) fn into_reader(self) -> Option<FileReader> {
        self.reader
    }

    #[must_use]
    pub(crate) fn mime_type_id(&self) -> &str {
        &self.mime_type_id
    }

    #[must_use]
    pub(crate) fn modified_at(&self) -> NaiveDateTime {
        self.modified_at
    }

    #[must_use]
    pub(crate) fn new(
        mime_type_id: String,
        size_bytes: u64,
        modified_at: NaiveDateTime,
        etag: Option<String>,
        file_name: Option<String>,
        outcome: ContentOutcome,
        selected_range: Option<(u64, u64)>,
        reader: Option<FileReader>,
    ) -> Self {
        Self {
            etag,
            file_name,
            mime_type_id,
            modified_at,
            outcome,
            reader,
            selected_range,
            size_bytes,
        }
    }

    #[must_use]
    pub(crate) fn outcome(&self) -> ContentOutcome {
        self.outcome
    }

    #[must_use]
    pub(crate) fn selected_range(&self) -> Option<(u64, u64)> {
        self.selected_range
    }

    #[must_use]
    pub(crate) fn size_bytes(&self) -> u64 {
        self.size_bytes
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) enum AssetTarget {
    Audio(NumericID),
    File(NumericID),
    Image(NumericID),
    Video(NumericID),
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum GetAssetContentError {
    #[error("the file record exists but its bytes are absent")]
    BytesMissing,
    #[error("the caller may not read the asset")]
    Forbidden,
    #[error("the library root is unavailable")]
    LibraryUnavailable,
    #[error("the asset does not exist")]
    NoSuchAsset,
    #[error("the caller does not exist")]
    NoSuchCaller,
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait GetAssetContentUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: GetAssetContentCommand,
    ) -> Pin<
        Box<
            dyn Future<Output = Result<GetAssetContentResponse, GetAssetContentError>>
                + Send
                + 'future,
        >,
    >;
}
