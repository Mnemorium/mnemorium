//! The `LibraryUnitOfWork` port.

use crate::domain::port::{
    AudioRepository, GalleryRepository, ImageRepository, MovieRepository, MusicAlbumRepository,
    MusicGroupRepository, MusicPlaylistRepository, SeriesRepository, UnitOfWork, VideoRepository,
};

pub(crate) trait LibraryUnitOfWork: UnitOfWork {
    fn audios(&mut self) -> impl AudioRepository + '_;

    fn galleries(&mut self) -> impl GalleryRepository + '_;

    fn images(&mut self) -> impl ImageRepository + '_;

    fn movies(&mut self) -> impl MovieRepository + '_;

    fn music_albums(&mut self) -> impl MusicAlbumRepository + '_;

    fn music_groups(&mut self) -> impl MusicGroupRepository + '_;

    fn music_playlists(&mut self) -> impl MusicPlaylistRepository + '_;

    fn series(&mut self) -> impl SeriesRepository + '_;

    fn videos(&mut self) -> impl VideoRepository + '_;
}
