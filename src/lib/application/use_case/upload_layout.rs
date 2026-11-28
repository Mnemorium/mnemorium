//! Library layout: the fixed library root, the staging root, and the paths
//! composed from them, kept in the application layer so the storage adapter
//! stays a pure filesystem-I/O boundary.

use std::path::{Path, PathBuf};

use crate::domain::NumericID;

pub(crate) const MEDIA_ROOT: &str = "media";

const DATA_ROOT: &str = "data";

const UPLOADS_FOLDER: &str = "uploads";

pub(crate) fn uploads_path() -> PathBuf {
    Path::new(DATA_ROOT).join(UPLOADS_FOLDER)
}

pub(crate) fn staged_path(upload_id: NumericID) -> PathBuf {
    uploads_path().join(upload_id.to_string())
}

pub(crate) fn media_root() -> PathBuf {
    PathBuf::from(MEDIA_ROOT)
}

pub(crate) fn media_path(relative: &str) -> PathBuf {
    media_root().join(relative)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_stored_file_is_addressed_relative_to_the_media_root() {
        // Act
        let stored = media_path("12_clip.mp4");

        // Assert: no `data/files` prefix survives; the recorded path resolves
        assert_eq!(stored, PathBuf::from("media").join("12_clip.mp4"));
    }

    #[tokio::test]
    async fn a_staged_file_is_addressed_under_data_uploads() {
        // Act
        let staged = staged_path(7);

        // Assert
        assert_eq!(staged, PathBuf::from("data").join("uploads").join("7"));
        assert_eq!(uploads_path(), PathBuf::from("data").join("uploads"));
    }
}
