//! The `FileStorage` port.

use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;

use chrono::NaiveDateTime;
use tokio::io::AsyncRead;

use crate::domain::model::{DIGEST_HEX_LENGTH, IntegrityHash};
use crate::domain::port::StorageError;

pub(crate) type FileReader = Pin<Box<dyn AsyncRead + Send>>;

#[non_exhaustive]
pub(crate) struct OpenedFile {
    pub reader: FileReader,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct PromotedFile {
    pub modified_at: NaiveDateTime,
    pub size_bytes: i64,
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait FileStorage: Send + Sync {
    fn add_chunk(
        &self,
        path: &Path,
        offset: u64,
        chunk: Vec<u8>,
    ) -> impl Future<Output = Result<bool, StorageError>> + Send;

    fn create_directory(
        &self,
        path: &Path,
    ) -> impl Future<Output = Result<(), StorageError>> + Send;

    fn create_upload_file(
        &self,
        path: &Path,
        file_size: u64,
    ) -> impl Future<Output = Result<(), StorageError>> + Send;

    fn delete_upload_file(
        &self,
        path: &Path,
    ) -> impl Future<Output = Result<(), StorageError>> + Send;

    fn directory_exist(
        &self,
        path: &Path,
    ) -> impl Future<Output = Result<bool, StorageError>> + Send;

    fn file_size(
        &self,
        path: &Path,
    ) -> impl Future<Output = Result<Option<u64>, StorageError>> + Send;

    fn integrity_hash(
        &self,
        path: &Path,
    ) -> impl Future<Output = Result<Option<IntegrityHash<DIGEST_HEX_LENGTH>>, StorageError>> + Send;

    fn list_staged(
        &self,
        path: &Path,
    ) -> impl Future<Output = Result<Vec<PathBuf>, StorageError>> + Send;

    fn open_range(
        &self,
        path: &Path,
        start: u64,
        length: Option<u64>,
    ) -> impl Future<Output = Result<Option<OpenedFile>, StorageError>> + Send;

    fn promote(
        &self,
        staged: &Path,
        final_path: &Path,
    ) -> impl Future<Output = Result<Option<PromotedFile>, StorageError>> + Send;

    fn restore(
        &self,
        final_path: &Path,
        staged: &Path,
    ) -> impl Future<Output = Result<(), StorageError>> + Send;
}
