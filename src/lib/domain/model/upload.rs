//! The `Upload` model.

use chrono::NaiveDateTime;

use crate::domain::NumericID;
use crate::domain::model::{DIGEST_HEX_LENGTH, IntegrityHash, IntegrityHashError};

pub(crate) const MAX_TOTAL_CHUNKS: usize = 67_108_864;

// important: The promoted file is named `{upload_id}_{file_name}` within the 255-byte
// file-system limit. `NumericID` is an `i64`, so its widest form is 19 digits and
// the file name may be at most 255 - 1 - 19 = 235 bytes.
pub(crate) const MAX_FILE_NAME_BYTES: usize = 235;

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum ChunkBitmapError {
    #[error("chunk number must be lower than the total number of chunks")]
    ChunkNumberOutOfRange,
    #[error("the total number of chunks must be greater than zero")]
    TotalChunksZero,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ChunkBitmap {
    bytes: Vec<u8>,
    total_chunks: usize,
}

impl ChunkBitmap {
    #[must_use]
    pub(crate) fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }

    fn bit_position(&self, chunk_number: usize) -> Result<(usize, u8), ChunkBitmapError> {
        if chunk_number >= self.total_chunks {
            return Err(ChunkBitmapError::ChunkNumberOutOfRange);
        }
        let byte_index = chunk_number >> 3u32;
        let bit_index = chunk_number % 8;
        let mask = 1u8
            .checked_shl(u32::try_from(bit_index).unwrap_or(0))
            .unwrap_or(0);
        Ok((byte_index, mask))
    }

    pub(crate) fn is_received(&self, chunk_number: usize) -> Result<bool, ChunkBitmapError> {
        let (byte_index, mask) = self.bit_position(chunk_number)?;
        Ok(self
            .bytes
            .get(byte_index)
            .is_some_and(|byte| byte & mask != 0))
    }

    pub(crate) fn mark_received(&mut self, chunk_number: usize) -> Result<(), ChunkBitmapError> {
        let (byte_index, mask) = self.bit_position(chunk_number)?;
        if let Some(byte) = self.bytes.get_mut(byte_index) {
            *byte |= mask;
        }
        Ok(())
    }

    #[must_use]
    pub(crate) fn total_chunks(&self) -> usize {
        self.total_chunks
    }

    pub(crate) fn try_complete(total_chunks: usize) -> Result<Self, ChunkBitmapError> {
        let mut bitmap = Self::try_new(total_chunks)?;
        bitmap.bytes.fill(u8::MAX);
        Ok(bitmap)
    }

    pub(crate) fn try_new(total_chunks: usize) -> Result<Self, ChunkBitmapError> {
        if total_chunks == 0 {
            return Err(ChunkBitmapError::TotalChunksZero);
        }
        Ok(Self {
            bytes: vec![0; byte_count(total_chunks)],
            total_chunks,
        })
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum UploadError {
    #[error("chunk number must be lower than the total number of chunks")]
    ChunkNumberOutOfRange,
    #[error(transparent)]
    IntegrityHash(#[from] IntegrityHashError),
    #[error("chunk size must be greater than zero")]
    InvalidChunkSize,
    #[error(
        "file name must be non-empty, must not start with a dot, must not contain a NUL byte, a path separator or a parent-directory segment, and must be at most {MAX_FILE_NAME_BYTES} bytes long"
    )]
    InvalidFileName,
    #[error("file size must be greater than zero")]
    InvalidFileSize,
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Upload {
    chunk_bitmap: ChunkBitmap,
    chunk_size: u64,
    created_at: NaiveDateTime,
    file_name: String,
    file_size: u64,
    id: NumericID,
    integrity_hash: IntegrityHash<DIGEST_HEX_LENGTH>,
    is_finished: bool,
    is_verifying: bool,
    mime_type_id: String,
    sealed_at: Option<NaiveDateTime>,
    user_id: NumericID,
}

impl Upload {
    #[must_use]
    pub(crate) fn can_finish(&self) -> bool {
        (0..self.chunk_bitmap.total_chunks)
            .all(|chunk_number| self.chunk_bitmap.is_received(chunk_number).unwrap_or(false))
    }

    #[must_use]
    pub(crate) fn chunk_bitmap(&self) -> &ChunkBitmap {
        &self.chunk_bitmap
    }

    #[must_use]
    pub(crate) fn chunk_size(&self) -> u64 {
        self.chunk_size
    }

    #[must_use]
    pub(crate) fn created_at(&self) -> NaiveDateTime {
        self.created_at
    }

    #[must_use]
    pub(crate) fn file_name(&self) -> &str {
        &self.file_name
    }

    #[must_use]
    pub(crate) fn file_size(&self) -> u64 {
        self.file_size
    }

    #[must_use]
    pub(crate) fn id(&self) -> NumericID {
        self.id
    }

    #[must_use]
    pub(crate) fn integrity_hash(&self) -> &IntegrityHash<DIGEST_HEX_LENGTH> {
        &self.integrity_hash
    }

    #[must_use]
    pub(crate) fn is_finished(&self) -> bool {
        self.is_finished
    }

    #[must_use]
    pub(crate) fn is_verifying(&self) -> bool {
        self.is_verifying
    }

    #[must_use]
    pub(crate) fn mime_type_id(&self) -> &str {
        &self.mime_type_id
    }

    pub(crate) fn record_chunk(&mut self, chunk_number: usize) -> Result<(), UploadError> {
        self.chunk_bitmap
            .mark_received(chunk_number)
            .map_err(|error| match error {
                ChunkBitmapError::ChunkNumberOutOfRange => UploadError::ChunkNumberOutOfRange,
                other @ ChunkBitmapError::TotalChunksZero => {
                    UploadError::Unknown(anyhow::Error::new(other))
                }
            })
    }

    pub(crate) fn seal(&mut self, sealed_at: NaiveDateTime) {
        self.is_verifying = true;
        self.sealed_at = Some(sealed_at);
    }

    #[must_use]
    pub(crate) fn sealed_at(&self) -> Option<NaiveDateTime> {
        self.sealed_at
    }

    #[must_use]
    pub(crate) fn total_chunks(&self) -> usize {
        let total = self.file_size.div_ceil(self.chunk_size);
        usize::try_from(total).unwrap_or(usize::MAX)
    }

    pub(crate) fn try_new(
        upload_id: NumericID,
        user_id: NumericID,
        file_name: String,
        file_size: u64,
        mime_type_id: String,
        chunk_size: u64,
        integrity_hash: IntegrityHash<DIGEST_HEX_LENGTH>,
        chunk_bitmap: ChunkBitmap,
        is_finished: bool,
        is_verifying: bool,
        sealed_at: Option<NaiveDateTime>,
        created_at: NaiveDateTime,
    ) -> Result<Self, UploadError> {
        let is_safe_file_name = !file_name.is_empty()
            && !file_name.starts_with('.')
            && !file_name.contains(['/', '\\'])
            && !file_name.contains('\0')
            && !file_name.contains("..")
            && file_name.len() <= MAX_FILE_NAME_BYTES;
        if !is_safe_file_name {
            return Err(UploadError::InvalidFileName);
        }
        if file_size == 0 {
            return Err(UploadError::InvalidFileSize);
        }
        if chunk_size == 0 {
            return Err(UploadError::InvalidChunkSize);
        }
        Ok(Self {
            chunk_bitmap,
            chunk_size,
            created_at,
            file_name,
            file_size,
            integrity_hash,
            is_finished,
            is_verifying,
            mime_type_id,
            sealed_at,
            id: upload_id,
            user_id,
        })
    }

    pub(crate) fn unseal(&mut self) {
        self.is_verifying = false;
        self.sealed_at = None;
    }

    #[must_use]
    pub(crate) fn user_id(&self) -> NumericID {
        self.user_id
    }
}

fn byte_count(total_chunks: usize) -> usize {
    total_chunks.div_ceil(8)
}
