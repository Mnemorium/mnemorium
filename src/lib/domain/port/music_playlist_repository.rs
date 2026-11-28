//! The `MusicPlaylistRepository` port.

use std::future::Future;

use crate::domain::NumericID;
use crate::domain::model::MusicPlaylist;
use crate::domain::port::RepositoryError;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct MusicPlaylistFilter {
    pub cover_image_id: Option<NumericID>,
    pub id: Option<NumericID>,
    pub is_public: Option<bool>,
    pub name: Option<String>,
    pub recording_id: Option<NumericID>,
    pub user_id: Option<NumericID>,
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait MusicPlaylistRepository: Send + Sync {
    fn create(
        &mut self,
        playlist: MusicPlaylist,
    ) -> impl Future<Output = Result<MusicPlaylist, RepositoryError>> + Send;

    fn delete(
        &mut self,
        filter: &MusicPlaylistFilter,
    ) -> impl Future<Output = Result<bool, RepositoryError>> + Send;

    fn save(
        &mut self,
        playlist: MusicPlaylist,
    ) -> impl Future<Output = Result<MusicPlaylist, RepositoryError>> + Send;

    fn search(
        &mut self,
        filter: &MusicPlaylistFilter,
    ) -> impl Future<Output = Result<Vec<MusicPlaylist>, RepositoryError>> + Send;
}

#[cfg(test)]
impl<T: MusicPlaylistRepository + ?Sized> MusicPlaylistRepository for &mut T {
    fn create(
        &mut self,
        playlist: MusicPlaylist,
    ) -> impl Future<Output = Result<MusicPlaylist, RepositoryError>> + Send {
        (**self).create(playlist)
    }

    fn delete(
        &mut self,
        filter: &MusicPlaylistFilter,
    ) -> impl Future<Output = Result<bool, RepositoryError>> + Send {
        (**self).delete(filter)
    }
    fn save(
        &mut self,
        playlist: MusicPlaylist,
    ) -> impl Future<Output = Result<MusicPlaylist, RepositoryError>> + Send {
        (**self).save(playlist)
    }

    fn search(
        &mut self,
        filter: &MusicPlaylistFilter,
    ) -> impl Future<Output = Result<Vec<MusicPlaylist>, RepositoryError>> + Send {
        (**self).search(filter)
    }
}
