//! The `MusicAlbumRepository` port.

use std::future::Future;

use crate::domain::NumericID;
use crate::domain::model::{MediumIndex, MusicAlbum, MusicMedium, MusicRecording};
use crate::domain::port::RepositoryError;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct MusicAlbumFilter {
    pub audio_id: Option<NumericID>,
    pub id: Option<NumericID>,
    pub music_group_id: Option<NumericID>,
    pub name: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct MusicRecordingFilter {
    pub audio_id: Option<NumericID>,
    pub id: Option<NumericID>,
    pub isrc_code: Option<String>,
    pub name: Option<String>,
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait MusicAlbumRepository: Send + Sync {
    fn count_tracks_by_album(
        &mut self,
        album_ids: &[NumericID],
    ) -> impl Future<Output = Result<Vec<(NumericID, MediumIndex, u64)>, RepositoryError>> + Send;

    fn create(
        &mut self,
        album: MusicAlbum,
    ) -> impl Future<Output = Result<MusicAlbum, RepositoryError>> + Send;

    fn delete_recording(
        &mut self,
        filter: &MusicRecordingFilter,
    ) -> impl Future<Output = Result<bool, RepositoryError>> + Send;

    fn medium_id(
        &mut self,
        album_id: NumericID,
        medium_index: u8,
    ) -> impl Future<Output = Result<Option<NumericID>, RepositoryError>> + Send;

    fn save(
        &mut self,
        album: MusicAlbum,
    ) -> impl Future<Output = Result<MusicAlbum, RepositoryError>> + Send;

    fn save_medium(
        &mut self,
        album_id: NumericID,
        medium: MusicMedium,
    ) -> impl Future<Output = Result<Option<MusicMedium>, RepositoryError>> + Send;

    fn save_recording(
        &mut self,
        recording: MusicRecording,
    ) -> impl Future<Output = Result<Option<MusicRecording>, RepositoryError>> + Send;

    fn search(
        &mut self,
        filter: &MusicAlbumFilter,
    ) -> impl Future<Output = Result<Vec<MusicAlbum>, RepositoryError>> + Send;

    fn search_recordings(
        &mut self,
        filter: &MusicRecordingFilter,
    ) -> impl Future<Output = Result<Vec<MusicRecording>, RepositoryError>> + Send;

    fn search_summaries(
        &mut self,
        filter: &MusicAlbumFilter,
    ) -> impl Future<Output = Result<Vec<MusicAlbum>, RepositoryError>> + Send;
}

#[cfg(test)]
impl<T: MusicAlbumRepository + ?Sized> MusicAlbumRepository for &mut T {
    fn count_tracks_by_album(
        &mut self,
        album_ids: &[NumericID],
    ) -> impl Future<Output = Result<Vec<(NumericID, MediumIndex, u64)>, RepositoryError>> + Send
    {
        (**self).count_tracks_by_album(album_ids)
    }

    fn create(
        &mut self,
        album: MusicAlbum,
    ) -> impl Future<Output = Result<MusicAlbum, RepositoryError>> + Send {
        (**self).create(album)
    }
    fn delete_recording(
        &mut self,
        filter: &MusicRecordingFilter,
    ) -> impl Future<Output = Result<bool, RepositoryError>> + Send {
        (**self).delete_recording(filter)
    }

    fn medium_id(
        &mut self,
        album_id: NumericID,
        medium_index: u8,
    ) -> impl Future<Output = Result<Option<NumericID>, RepositoryError>> + Send {
        (**self).medium_id(album_id, medium_index)
    }

    fn save(
        &mut self,
        album: MusicAlbum,
    ) -> impl Future<Output = Result<MusicAlbum, RepositoryError>> + Send {
        (**self).save(album)
    }

    fn save_medium(
        &mut self,
        album_id: NumericID,
        medium: MusicMedium,
    ) -> impl Future<Output = Result<Option<MusicMedium>, RepositoryError>> + Send {
        (**self).save_medium(album_id, medium)
    }

    fn save_recording(
        &mut self,
        recording: MusicRecording,
    ) -> impl Future<Output = Result<Option<MusicRecording>, RepositoryError>> + Send {
        (**self).save_recording(recording)
    }

    fn search(
        &mut self,
        filter: &MusicAlbumFilter,
    ) -> impl Future<Output = Result<Vec<MusicAlbum>, RepositoryError>> + Send {
        (**self).search(filter)
    }

    fn search_recordings(
        &mut self,
        filter: &MusicRecordingFilter,
    ) -> impl Future<Output = Result<Vec<MusicRecording>, RepositoryError>> + Send {
        (**self).search_recordings(filter)
    }

    fn search_summaries(
        &mut self,
        filter: &MusicAlbumFilter,
    ) -> impl Future<Output = Result<Vec<MusicAlbum>, RepositoryError>> + Send {
        (**self).search_summaries(filter)
    }
}
