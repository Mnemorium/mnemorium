//! The `Library` use-case factory port.

use std::sync::Arc;

use crate::application::port::{
    AddGalleryItemUseCase, ApplyMovieUseCase, ApplyMusicAlbumUseCase, ApplySeriesEpisodeUseCase,
    ApplySeriesUseCase, CreateGalleryUseCase, CreateMovieUseCase, CreateMusicAlbumUseCase,
    CreateMusicGroupUseCase, CreatePlaylistUseCase, CreateSeriesUseCase, DeleteGalleryItemUseCase,
    DeleteGalleryUseCase, DeletePlaylistUseCase, GetAlbumMediumUseCase, GetAlbumTrackUseCase,
    GetAlbumUseCase, GetGalleryItemUseCase, GetGalleryUseCase, GetMovieUseCase,
    GetMusicGroupUseCase, GetPlaylistTrackUseCase, GetPlaylistUseCase, GetSeriesEpisodeUseCase,
    GetSeriesSeasonUseCase, GetSeriesUseCase, IdentifyMusicUseCase, IdentifyVideoUseCase,
    IngestMediaUseCase, ListAlbumTracksUseCase, ListAlbumsUseCase, ListGalleriesUseCase,
    ListMoviesUseCase, ListMusicGroupsUseCase, ListPlaylistsUseCase, ListSeriesEpisodesUseCase,
    ListSeriesUseCase, PatchAlbumTrackUseCase, PutAlbumMediumUseCase, PutAlbumTrackUseCase,
    PutSeriesEpisodeUseCase, PutSeriesSeasonUseCase, RemovePlaylistTrackUseCase,
    ReorderPlaylistTracksUseCase, ResolveMusicMetadataUseCase, ResolveVideoMetadataUseCase,
    UpdateMovieUseCase, UpdateMusicAlbumUseCase, UpdateMusicGroupUseCase, UpdatePlaylistUseCase,
    UpdateSeriesEpisodeUseCase, UpdateSeriesSeasonUseCase, UpdateSeriesUseCase,
};

#[cfg_attr(test, mockall::automock)]
pub(crate) trait LibraryUseCaseFactory: Send + Sync {
    fn add_gallery_item(&self) -> Arc<dyn AddGalleryItemUseCase>;

    fn apply_movie(&self) -> Arc<dyn ApplyMovieUseCase>;

    fn apply_music_album(&self) -> Arc<dyn ApplyMusicAlbumUseCase>;

    fn apply_series(&self) -> Arc<dyn ApplySeriesUseCase>;

    fn apply_series_episode(&self) -> Arc<dyn ApplySeriesEpisodeUseCase>;

    fn create_gallery(&self) -> Arc<dyn CreateGalleryUseCase>;

    fn create_movie(&self) -> Arc<dyn CreateMovieUseCase>;

    fn create_music_album(&self) -> Arc<dyn CreateMusicAlbumUseCase>;

    fn create_music_group(&self) -> Arc<dyn CreateMusicGroupUseCase>;

    fn create_playlist(&self) -> Arc<dyn CreatePlaylistUseCase>;

    fn create_series(&self) -> Arc<dyn CreateSeriesUseCase>;

    fn delete_gallery(&self) -> Arc<dyn DeleteGalleryUseCase>;

    fn delete_gallery_item(&self) -> Arc<dyn DeleteGalleryItemUseCase>;

    fn delete_playlist(&self) -> Arc<dyn DeletePlaylistUseCase>;

    fn get_album(&self) -> Arc<dyn GetAlbumUseCase>;

    fn get_album_medium(&self) -> Arc<dyn GetAlbumMediumUseCase>;

    fn get_album_track(&self) -> Arc<dyn GetAlbumTrackUseCase>;

    fn get_gallery(&self) -> Arc<dyn GetGalleryUseCase>;

    fn get_gallery_item(&self) -> Arc<dyn GetGalleryItemUseCase>;

    fn get_movie(&self) -> Arc<dyn GetMovieUseCase>;

    fn get_music_group(&self) -> Arc<dyn GetMusicGroupUseCase>;

    fn get_playlist(&self) -> Arc<dyn GetPlaylistUseCase>;

    fn get_playlist_track(&self) -> Arc<dyn GetPlaylistTrackUseCase>;

    fn get_series(&self) -> Arc<dyn GetSeriesUseCase>;

    fn get_series_episode(&self) -> Arc<dyn GetSeriesEpisodeUseCase>;

    fn get_series_season(&self) -> Arc<dyn GetSeriesSeasonUseCase>;

    fn identify_music(&self) -> Arc<dyn IdentifyMusicUseCase>;

    fn identify_video(&self) -> Arc<dyn IdentifyVideoUseCase>;

    fn ingest_media(&self) -> Arc<dyn IngestMediaUseCase>;

    fn list_album_tracks(&self) -> Arc<dyn ListAlbumTracksUseCase>;

    fn list_albums(&self) -> Arc<dyn ListAlbumsUseCase>;

    fn list_galleries(&self) -> Arc<dyn ListGalleriesUseCase>;

    fn list_movies(&self) -> Arc<dyn ListMoviesUseCase>;

    fn list_music_groups(&self) -> Arc<dyn ListMusicGroupsUseCase>;

    fn list_playlists(&self) -> Arc<dyn ListPlaylistsUseCase>;

    fn list_series(&self) -> Arc<dyn ListSeriesUseCase>;

    fn list_series_episodes(&self) -> Arc<dyn ListSeriesEpisodesUseCase>;

    fn patch_album_track(&self) -> Arc<dyn PatchAlbumTrackUseCase>;

    fn put_album_medium(&self) -> Arc<dyn PutAlbumMediumUseCase>;

    fn put_album_track(&self) -> Arc<dyn PutAlbumTrackUseCase>;

    fn put_series_episode(&self) -> Arc<dyn PutSeriesEpisodeUseCase>;

    fn put_series_season(&self) -> Arc<dyn PutSeriesSeasonUseCase>;

    fn remove_playlist_track(&self) -> Arc<dyn RemovePlaylistTrackUseCase>;

    fn reorder_playlist_tracks(&self) -> Arc<dyn ReorderPlaylistTracksUseCase>;

    fn resolve_music_metadata(&self) -> Arc<dyn ResolveMusicMetadataUseCase>;

    fn resolve_video_metadata(&self) -> Arc<dyn ResolveVideoMetadataUseCase>;

    fn update_movie(&self) -> Arc<dyn UpdateMovieUseCase>;

    fn update_music_album(&self) -> Arc<dyn UpdateMusicAlbumUseCase>;

    fn update_music_group(&self) -> Arc<dyn UpdateMusicGroupUseCase>;

    fn update_playlist(&self) -> Arc<dyn UpdatePlaylistUseCase>;

    fn update_series(&self) -> Arc<dyn UpdateSeriesUseCase>;

    fn update_series_episode(&self) -> Arc<dyn UpdateSeriesEpisodeUseCase>;

    fn update_series_season(&self) -> Arc<dyn UpdateSeriesSeasonUseCase>;
}
