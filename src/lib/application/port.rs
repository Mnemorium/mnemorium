//! The application ports: each use case's command, response, error and factory types.

#![allow(
    clippy::struct_field_names,
    reason = "a port item names its fields after the identifiers the API and SQL sections mandate, and mockall names a mock's fields after the trait methods"
)]

mod add_gallery_item;
mod apply_movie;
mod apply_music_album;
mod apply_series;
mod apply_series_episode;
mod asset_use_case_factory;
mod begin_upload;
mod cancel_upload;
mod complete_upload;
mod create_gallery;
mod create_movie;
mod create_music_album;
mod create_music_group;
mod create_playlist;
mod create_series;
mod delete_gallery;
mod delete_gallery_item;
mod delete_playlist;
mod delete_user;
mod ensure_storage_directories;
mod get_album;
mod get_album_medium;
mod get_album_track;
mod get_asset_content;
mod get_audio;
mod get_current_user;
mod get_file;
mod get_gallery;
mod get_gallery_item;
mod get_image;
mod get_movie;
mod get_music_group;
mod get_permission_summary;
mod get_playlist;
mod get_playlist_track;
mod get_resource_permission;
mod get_series;
mod get_series_episode;
mod get_series_season;
mod get_upload;
mod get_user;
mod get_video;
mod identify_music;
mod identify_video;
mod identity_use_case_factory;
mod ingest_media;
mod initialize_root_admin;
mod library_use_case_factory;
mod list_album_tracks;
mod list_albums;
mod list_files;
mod list_galleries;
mod list_movies;
mod list_music_groups;
mod list_playlists;
mod list_series;
mod list_series_episodes;
mod list_users;
mod load_configuration;
mod load_state;
mod login_user;
mod media_change_source;
mod patch_album_track;
mod patch_credential;
mod put_album_medium;
mod put_album_track;
mod put_resource_permission;
mod put_series_episode;
mod put_series_season;
mod reap_uploads;
mod regenerate_token;
mod register_user;
mod remove_playlist_track;
mod reorder_playlist_tracks;
mod resolve_music_metadata;
mod resolve_video_metadata;
mod revoke_share;
mod setup_root_admin;
mod share_resource;
mod update_movie;
mod update_music_album;
mod update_music_group;
mod update_playlist;
mod update_series;
mod update_series_episode;
mod update_series_season;
mod update_user;
mod user_use_case_factory;
mod write_upload_chunk;

pub(crate) use self::add_gallery_item::{
    AddGalleryItemCommand, AddGalleryItemError, AddGalleryItemResponse, AddGalleryItemUseCase,
};
pub(crate) use self::apply_movie::{
    ApplyMovieCommand, ApplyMovieError, ApplyMovieResponse, ApplyMovieUseCase,
};
pub(crate) use self::apply_music_album::{
    AlbumPlacement, ApplyMusicAlbumCommand, ApplyMusicAlbumError, ApplyMusicAlbumResponse,
    ApplyMusicAlbumUseCase,
};
pub(crate) use self::apply_series::{
    ApplySeriesCommand, ApplySeriesError, ApplySeriesResponse, ApplySeriesUseCase,
};
pub(crate) use self::apply_series_episode::{
    ApplySeriesEpisodeCommand, ApplySeriesEpisodeError, ApplySeriesEpisodeResponse,
    ApplySeriesEpisodeUseCase,
};
pub(crate) use self::asset_use_case_factory::AssetUseCaseFactory;
#[cfg(test)]
pub(crate) use self::asset_use_case_factory::MockAssetUseCaseFactory;
pub(crate) use self::begin_upload::{
    BeginUploadCommand, BeginUploadError, BeginUploadResponse, BeginUploadUseCase,
};
pub(crate) use self::cancel_upload::{CancelUploadCommand, CancelUploadError, CancelUploadUseCase};
pub(crate) use self::complete_upload::{
    CompleteUploadCommand, CompleteUploadError, CompleteUploadResponse, CompleteUploadUseCase,
};
pub(crate) use self::create_gallery::{
    CreateGalleryCommand, CreateGalleryError, CreateGalleryResponse, CreateGalleryUseCase,
};
pub(crate) use self::create_movie::{
    CreateMovieCommand, CreateMovieError, CreateMovieResponse, CreateMovieUseCase,
};
pub(crate) use self::create_music_album::{
    CreateMusicAlbumCommand, CreateMusicAlbumError, CreateMusicAlbumResponse,
    CreateMusicAlbumUseCase,
};
pub(crate) use self::create_music_group::{
    CreateMusicGroupCommand, CreateMusicGroupError, CreateMusicGroupResponse,
    CreateMusicGroupUseCase,
};
pub(crate) use self::create_playlist::{
    CreatePlaylistCommand, CreatePlaylistError, CreatePlaylistResponse, CreatePlaylistUseCase,
};
pub(crate) use self::create_series::{
    CreateSeriesCommand, CreateSeriesError, CreateSeriesResponse, CreateSeriesUseCase,
};
pub(crate) use self::delete_gallery::{
    DeleteGalleryCommand, DeleteGalleryError, DeleteGalleryUseCase,
};
pub(crate) use self::delete_gallery_item::{
    DeleteGalleryItemCommand, DeleteGalleryItemError, DeleteGalleryItemUseCase,
};
pub(crate) use self::delete_playlist::{
    DeletePlaylistCommand, DeletePlaylistError, DeletePlaylistUseCase,
};
pub(crate) use self::delete_user::{DeleteUserCommand, DeleteUserError, DeleteUserUseCase};
pub(crate) use self::ensure_storage_directories::{
    EnsureStorageDirectoriesCommand, EnsureStorageDirectoriesError,
    EnsureStorageDirectoriesResponse, EnsureStorageDirectoriesUseCase,
};
pub(crate) use self::get_album::{
    GetAlbumCommand, GetAlbumError, GetAlbumMediumItem, GetAlbumResponse, GetAlbumUseCase,
};
pub(crate) use self::get_album_medium::{
    GetAlbumMediumCommand, GetAlbumMediumError, GetAlbumMediumResponse, GetAlbumMediumUseCase,
};
pub(crate) use self::get_album_track::{
    GetAlbumTrackCommand, GetAlbumTrackError, GetAlbumTrackResponse, GetAlbumTrackUseCase,
};
pub(crate) use self::get_asset_content::{
    AssetTarget, ContentOutcome, GetAssetContentCommand, GetAssetContentError,
    GetAssetContentResponse, GetAssetContentUseCase,
};
pub(crate) use self::get_audio::{
    GetAudioCommand, GetAudioError, GetAudioResponse, GetAudioUseCase,
};
pub(crate) use self::get_current_user::{
    GetCurrentUserCommand, GetCurrentUserError, GetCurrentUserResponse, GetCurrentUserUseCase,
};
pub(crate) use self::get_file::{GetFileCommand, GetFileError, GetFileResponse, GetFileUseCase};
pub(crate) use self::get_gallery::{
    GalleryItemSummary, GetGalleryCommand, GetGalleryError, GetGalleryResponse, GetGalleryUseCase,
};
pub(crate) use self::get_gallery_item::{
    GetGalleryItemCommand, GetGalleryItemError, GetGalleryItemResponse, GetGalleryItemUseCase,
};
pub(crate) use self::get_image::{
    GetImageCommand, GetImageError, GetImageResponse, GetImageUseCase,
};
pub(crate) use self::get_movie::{
    GetMovieCommand, GetMovieError, GetMovieResponse, GetMovieUseCase,
};
pub(crate) use self::get_music_group::{
    GetMusicGroupCommand, GetMusicGroupError, GetMusicGroupResponse, GetMusicGroupUseCase,
};
pub(crate) use self::get_permission_summary::{
    GetPermissionSummaryCommand, GetPermissionSummaryUseCase, GrantedResource,
    PermissionDecisionQuery, PermissionError, PermissionSummary,
};
pub(crate) use self::get_playlist::{
    GetPlaylistCommand, GetPlaylistError, GetPlaylistResponse, GetPlaylistUseCase,
};
pub(crate) use self::get_playlist_track::{
    GetPlaylistTrackCommand, GetPlaylistTrackError, GetPlaylistTrackResponse,
    GetPlaylistTrackUseCase,
};
pub(crate) use self::get_resource_permission::{
    GetResourcePermissionCommand, GetResourcePermissionUseCase, ResourcePermission,
};
pub(crate) use self::get_series::{
    GetSeriesCommand, GetSeriesError, GetSeriesResponse, GetSeriesSeasonItem, GetSeriesUseCase,
};
pub(crate) use self::get_series_episode::{
    GetSeriesEpisodeCommand, GetSeriesEpisodeError, GetSeriesEpisodeResponse,
    GetSeriesEpisodeUseCase,
};
pub(crate) use self::get_series_season::{
    GetSeriesSeasonCommand, GetSeriesSeasonError, GetSeriesSeasonResponse, GetSeriesSeasonUseCase,
};
pub(crate) use self::get_upload::{
    GetUploadCommand, GetUploadError, GetUploadResponse, GetUploadUseCase,
};
pub(crate) use self::get_user::{GetUserCommand, GetUserError, GetUserResponse, GetUserUseCase};
pub(crate) use self::get_video::{
    GetVideoCommand, GetVideoError, GetVideoResponse, GetVideoUseCase,
};
pub(crate) use self::identify_music::{
    IdentifyMusicCommand, IdentifyMusicError, IdentifyMusicResponse, IdentifyMusicUseCase,
};
pub(crate) use self::identify_video::{
    IdentifyVideoCommand, IdentifyVideoError, IdentifyVideoResponse, IdentifyVideoUseCase,
};
pub(crate) use self::identity_use_case_factory::IdentityUseCaseFactory;
#[cfg(test)]
pub(crate) use self::identity_use_case_factory::MockIdentityUseCaseFactory;
#[cfg(test)]
pub(crate) use self::ingest_media::MockIngestMediaUseCase;
pub(crate) use self::ingest_media::{
    IngestMediaCommand, IngestMediaError, IngestMediaResponse, IngestMediaUseCase, IngestRequest,
};
pub(crate) use self::initialize_root_admin::{
    InitializeRootAdminCommand, InitializeRootAdminError, InitializeRootAdminResponse,
    InitializeRootAdminUseCase,
};
pub(crate) use self::library_use_case_factory::LibraryUseCaseFactory;
#[cfg(test)]
pub(crate) use self::library_use_case_factory::MockLibraryUseCaseFactory;
pub(crate) use self::list_album_tracks::{
    ListAlbumTracksCommand, ListAlbumTracksError, ListAlbumTracksItem, ListAlbumTracksResponse,
    ListAlbumTracksUseCase,
};
pub(crate) use self::list_albums::{
    ListAlbumsCommand, ListAlbumsError, ListAlbumsItem, ListAlbumsMediumItem, ListAlbumsResponse,
    ListAlbumsUseCase,
};
pub(crate) use self::list_files::{
    ListFilesCommand, ListFilesError, ListFilesResponse, ListFilesUseCase,
};
pub(crate) use self::list_galleries::{
    ListGalleriesCommand, ListGalleriesError, ListGalleriesItem, ListGalleriesResponse,
    ListGalleriesUseCase,
};
pub(crate) use self::list_movies::{
    ListMoviesCommand, ListMoviesError, ListMoviesItem, ListMoviesResponse, ListMoviesUseCase,
};
pub(crate) use self::list_music_groups::{
    ListMusicGroupsCommand, ListMusicGroupsError, ListMusicGroupsItem, ListMusicGroupsResponse,
    ListMusicGroupsUseCase,
};
pub(crate) use self::list_playlists::{
    ListPlaylistsCommand, ListPlaylistsError, ListPlaylistsItem, ListPlaylistsResponse,
    ListPlaylistsUseCase,
};
pub(crate) use self::list_series::{
    ListSeriesCommand, ListSeriesError, ListSeriesItem, ListSeriesResponse, ListSeriesUseCase,
};
pub(crate) use self::list_series_episodes::{
    ListSeriesEpisodesCommand, ListSeriesEpisodesError, ListSeriesEpisodesItem,
    ListSeriesEpisodesResponse, ListSeriesEpisodesUseCase,
};
pub(crate) use self::list_users::{
    ListUsersCommand, ListUsersError, ListUsersResponse, ListUsersUseCase,
};
pub(crate) use self::load_configuration::{
    LoadConfigurationError, LoadConfigurationResponse, LoadConfigurationUseCase,
};
pub(crate) use self::load_state::{
    DATABASE_PATH, JWT_SECRET_VARIABLE, LoadStateError, LoadStateResponse, LoadStateUseCase,
    PEPPER_VARIABLE, SECRET_LENGTH, STATE_PATH, StateSeedSource, StateSeeds,
};
pub(crate) use self::login_user::{LoginUserCommand, LoginUserError, LoginUserUseCase};
#[cfg(test)]
pub(crate) use self::media_change_source::MockMediaChangeSource;
pub(crate) use self::media_change_source::{
    MediaChange, MediaChangeSource, MediaChangeSourceError,
};
pub(crate) use self::patch_album_track::{
    PatchAlbumTrackCommand, PatchAlbumTrackError, PatchAlbumTrackResponse, PatchAlbumTrackUseCase,
};
pub(crate) use self::patch_credential::{
    PatchCredentialCommand, PatchCredentialError, PatchCredentialUseCase,
};
pub(crate) use self::put_album_medium::{
    PutAlbumMediumCommand, PutAlbumMediumError, PutAlbumMediumResponse, PutAlbumMediumUseCase,
};
pub(crate) use self::put_album_track::{
    PutAlbumTrackCommand, PutAlbumTrackError, PutAlbumTrackResponse, PutAlbumTrackUseCase,
};
pub(crate) use self::put_resource_permission::{
    GrantRequest, PutResourcePermissionCommand, PutResourcePermissionUseCase,
};
pub(crate) use self::put_series_episode::{
    PutSeriesEpisodeCommand, PutSeriesEpisodeError, PutSeriesEpisodeResponse,
    PutSeriesEpisodeUseCase,
};
pub(crate) use self::put_series_season::{
    PutSeriesSeasonCommand, PutSeriesSeasonError, PutSeriesSeasonResponse, PutSeriesSeasonUseCase,
};
#[cfg(test)]
pub(crate) use self::reap_uploads::MockReapUploadsUseCase;
pub(crate) use self::reap_uploads::{
    ReapUploadsCommand, ReapUploadsError, ReapUploadsResponse, ReapUploadsUseCase,
};
pub(crate) use self::regenerate_token::{
    RegenerateTokenCommand, RegenerateTokenError, RegenerateTokenUseCase,
};
pub(crate) use self::register_user::{
    RegisterUserCommand, RegisterUserError, RegisterUserResponse, RegisterUserUseCase,
};
pub(crate) use self::remove_playlist_track::{
    RemovePlaylistTrackCommand, RemovePlaylistTrackError, RemovePlaylistTrackUseCase,
};
pub(crate) use self::reorder_playlist_tracks::{
    ReorderPlaylistTracksCommand, ReorderPlaylistTracksError, ReorderPlaylistTracksResponse,
    ReorderPlaylistTracksUseCase,
};
pub(crate) use self::resolve_music_metadata::{
    ResolveMusicMetadataCommand, ResolveMusicMetadataError, ResolveMusicMetadataResponse,
    ResolveMusicMetadataUseCase,
};
pub(crate) use self::resolve_video_metadata::{
    ResolveVideoMetadataCommand, ResolveVideoMetadataError, ResolveVideoMetadataResponse,
    ResolveVideoMetadataUseCase,
};
pub(crate) use self::revoke_share::{RevokeShareCommand, RevokeShareUseCase};
pub(crate) use self::setup_root_admin::{
    SetupRootAdminCommand, SetupRootAdminError, SetupRootAdminUseCase,
};
pub(crate) use self::share_resource::{ShareResourceCommand, ShareResourceUseCase};
pub(crate) use self::update_movie::{
    UpdateMovieCommand, UpdateMovieError, UpdateMovieResponse, UpdateMovieUseCase,
};
pub(crate) use self::update_music_album::{
    UpdateMusicAlbumCommand, UpdateMusicAlbumError, UpdateMusicAlbumResponse,
    UpdateMusicAlbumUseCase,
};
pub(crate) use self::update_music_group::{
    UpdateMusicGroupCommand, UpdateMusicGroupError, UpdateMusicGroupResponse,
    UpdateMusicGroupUseCase,
};
pub(crate) use self::update_playlist::{
    UpdatePlaylistCommand, UpdatePlaylistError, UpdatePlaylistResponse, UpdatePlaylistUseCase,
};
pub(crate) use self::update_series::{
    UpdateSeriesCommand, UpdateSeriesError, UpdateSeriesResponse, UpdateSeriesUseCase,
};
pub(crate) use self::update_series_episode::{
    UpdateSeriesEpisodeCommand, UpdateSeriesEpisodeError, UpdateSeriesEpisodeResponse,
    UpdateSeriesEpisodeUseCase,
};
pub(crate) use self::update_series_season::{
    UpdateSeriesSeasonCommand, UpdateSeriesSeasonError, UpdateSeriesSeasonResponse,
    UpdateSeriesSeasonUseCase,
};
pub(crate) use self::update_user::{
    UpdateUserCommand, UpdateUserError, UpdateUserResponse, UpdateUserUseCase,
};
#[cfg(test)]
pub(crate) use self::user_use_case_factory::MockUserUseCaseFactory;
pub(crate) use self::user_use_case_factory::UserUseCaseFactory;
pub(crate) use self::write_upload_chunk::{
    WriteUploadChunkCommand, WriteUploadChunkError, WriteUploadChunkResponse,
    WriteUploadChunkUseCase,
};
