//! The `ListFiles` use-case port.

use std::future::Future;
use std::pin::Pin;

use crate::domain::NumericID;

use super::get_file::GetFileResponse;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct ListFilesCommand {
    caller_id: NumericID,
    limit: Option<usize>,
    offset: Option<usize>,
    path: Option<String>,
}

impl ListFilesCommand {
    #[must_use]
    pub(crate) fn caller_id(&self) -> NumericID {
        self.caller_id
    }

    #[must_use]
    pub(crate) fn limit(&self) -> Option<usize> {
        self.limit
    }

    #[must_use]
    pub(crate) fn new(
        caller_id: NumericID,
        path: Option<String>,
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> Self {
        Self {
            caller_id,
            limit,
            offset,
            path,
        }
    }

    #[must_use]
    pub(crate) fn offset(&self) -> Option<usize> {
        self.offset
    }

    #[must_use]
    pub(crate) fn path(&self) -> Option<&str> {
        self.path.as_deref()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct ListFilesResponse {
    files: Vec<GetFileResponse>,
    total: usize,
}

impl ListFilesResponse {
    #[must_use]
    pub(crate) fn files(&self) -> &[GetFileResponse] {
        &self.files
    }

    #[must_use]
    pub(crate) fn new(files: Vec<GetFileResponse>, total: usize) -> Self {
        Self { files, total }
    }

    #[must_use]
    pub(crate) fn total(&self) -> usize {
        self.total
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum ListFilesError {
    #[error("the authenticated user does not exist")]
    NoSuchCaller,
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait ListFilesUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: ListFilesCommand,
    ) -> Pin<Box<dyn Future<Output = Result<ListFilesResponse, ListFilesError>> + Send + 'future>>;
}
