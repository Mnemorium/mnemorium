//! The `WriteUploadChunk` use-case port.

use std::future::Future;
use std::pin::Pin;

use chrono::NaiveDateTime;

use crate::domain::NumericID;
use crate::domain::model::{DIGEST_HEX_LENGTH, IntegrityHash};

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct WriteUploadChunkCommand {
    chunk: Vec<u8>,
    chunk_number: u64,
    content_digest: IntegrityHash<DIGEST_HEX_LENGTH>,
    start: u64,
    total: u64,
    upload_id: NumericID,
    user_id: NumericID,
}

impl WriteUploadChunkCommand {
    #[must_use]
    pub(crate) fn chunk(&self) -> &[u8] {
        &self.chunk
    }

    #[must_use]
    pub(crate) fn chunk_number(&self) -> u64 {
        self.chunk_number
    }

    #[must_use]
    pub(crate) fn content_digest(&self) -> &IntegrityHash<DIGEST_HEX_LENGTH> {
        &self.content_digest
    }

    #[must_use]
    pub(crate) fn new(
        upload_id: NumericID,
        chunk_number: u64,
        start: u64,
        total: u64,
        chunk: Vec<u8>,
        content_digest: IntegrityHash<DIGEST_HEX_LENGTH>,
        user_id: NumericID,
    ) -> Self {
        Self {
            chunk,
            chunk_number,
            content_digest,
            start,
            total,
            upload_id,
            user_id,
        }
    }

    #[must_use]
    pub(crate) fn start(&self) -> u64 {
        self.start
    }

    #[must_use]
    pub(crate) fn total(&self) -> u64 {
        self.total
    }

    #[must_use]
    pub(crate) fn upload_id(&self) -> NumericID {
        self.upload_id
    }

    #[must_use]
    pub(crate) fn user_id(&self) -> NumericID {
        self.user_id
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct WriteUploadChunkResponse {
    bitmap: String,
    expires_at: NaiveDateTime,
    file_id: Option<NumericID>,
    is_finished: bool,
    total_chunks: usize,
}

impl WriteUploadChunkResponse {
    #[must_use]
    pub(crate) fn bitmap(&self) -> &str {
        &self.bitmap
    }

    #[must_use]
    pub(crate) fn expires_at(&self) -> NaiveDateTime {
        self.expires_at
    }

    #[must_use]
    pub(crate) fn file_id(&self) -> Option<NumericID> {
        self.file_id
    }

    #[must_use]
    pub(crate) fn is_finished(&self) -> bool {
        self.is_finished
    }

    #[must_use]
    pub(crate) fn new(
        bitmap: String,
        expires_at: NaiveDateTime,
        file_id: Option<NumericID>,
        is_finished: bool,
        total_chunks: usize,
    ) -> Self {
        Self {
            bitmap,
            expires_at,
            file_id,
            is_finished,
            total_chunks,
        }
    }

    #[must_use]
    pub(crate) fn total_chunks(&self) -> usize {
        self.total_chunks
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum WriteUploadChunkError {
    #[error("the upload session has already been finished")]
    AlreadyFinished,
    #[error("the upload session is being verified")]
    CompletionInProgress,
    #[error("the upload session has expired")]
    Expired,
    #[error("the chunk is invalid")]
    InvalidChunk,
    #[error("the chunk number is out of range")]
    InvalidChunkNumber,
    #[error("the chunk range does not match the chunk number")]
    InvalidChunkRange,
    #[error("the declared total does not match the upload's file size")]
    InvalidChunkTotal,
    #[error("the content digest does not match the chunk")]
    InvalidContentDigest,
    #[error("the authenticated user does not exist")]
    NoSuchCaller,
    #[error("no upload session matches this identifier")]
    NoSuchUpload,
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait WriteUploadChunkUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: WriteUploadChunkCommand,
    ) -> Pin<
        Box<
            dyn Future<Output = Result<WriteUploadChunkResponse, WriteUploadChunkError>>
                + Send
                + 'future,
        >,
    >;
}
