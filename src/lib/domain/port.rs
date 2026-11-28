//! The domain's outbound ports.

mod asset_unit_of_work;
mod audio_repository;
mod configuration_source;
mod content_hasher;
mod content_type_sniffer;
mod credential_repository;
mod datastore_presence;
mod error;
mod file_repository;
mod file_storage;
mod gallery_repository;
mod grant_repository;
mod identity_unit_of_work;
mod image_repository;
mod instance_state_store;
mod library_unit_of_work;
mod login_attempt_limiter;
mod media_probe;
mod media_source;
mod mime_type_repository;
mod movie_repository;
mod music_album_repository;
mod music_group_repository;
mod music_metadata_provider;
mod music_playlist_repository;
mod password_generator;
mod password_hasher;
mod resource_repository;
mod secret_generator;
mod series_repository;
mod setup_attempt_limiter;
mod setup_grant_repository;
mod token_provider;
mod unit_of_work;
mod upload_repository;
mod user_repository;
mod user_unit_of_work;
mod video_metadata_provider;
mod video_repository;

pub(crate) use self::asset_unit_of_work::AssetUnitOfWork;
#[cfg(test)]
pub(crate) use self::audio_repository::MockAudioRepository;
pub(crate) use self::audio_repository::{AudioFilter, AudioRepository};
pub(crate) use self::configuration_source::{
    ConfigurationSource, EnvironmentConfiguration, LoadedFileConfiguration,
};
#[cfg(test)]
pub(crate) use self::configuration_source::{
    MockConfigurationSource, MockEnvironmentConfiguration,
};
pub(crate) use self::content_hasher::{ContentHasher, ContentHasherSession};
#[cfg(test)]
pub(crate) use self::content_hasher::{MockContentHasher, MockContentHasherSession};
pub(crate) use self::content_type_sniffer::ContentTypeSniffer;
#[cfg(test)]
pub(crate) use self::content_type_sniffer::MockContentTypeSniffer;
#[cfg(test)]
pub(crate) use self::credential_repository::MockCredentialRepository;
pub(crate) use self::credential_repository::{CredentialFilter, CredentialRepository};
pub(crate) use self::datastore_presence::DatastorePresence;
#[cfg(test)]
pub(crate) use self::datastore_presence::MockDatastorePresence;
pub(crate) use self::error::{
    ConfigurationSourceError, ContentHasherError, ContentTypeSnifferError, DatastorePresenceError,
    ExternalServiceError, InstanceStateStoreError, MediaProbeError, MediaSourceError,
    PasswordGeneratorError, PasswordHasherError, RepositoryError, SecretGeneratorError,
    StateSeedSourceError, StorageError, TokenProviderError, UnitOfWorkError,
};
#[cfg(test)]
pub(crate) use self::file_repository::MockFileRepository;
pub(crate) use self::file_repository::{FileFilter, FileRepository};
#[cfg(test)]
pub(crate) use self::file_storage::MockFileStorage;
pub(crate) use self::file_storage::{FileReader, FileStorage, OpenedFile, PromotedFile};
#[cfg(test)]
pub(crate) use self::gallery_repository::MockGalleryRepository;
pub(crate) use self::gallery_repository::{
    GalleryFilter, GalleryItemDetail, GalleryItemFilter, GalleryRepository,
};
#[cfg(test)]
pub(crate) use self::grant_repository::MockGrantRepository;
pub(crate) use self::grant_repository::{GrantFilter, GrantRepository};
pub(crate) use self::identity_unit_of_work::IdentityUnitOfWork;
#[cfg(test)]
pub(crate) use self::image_repository::MockImageRepository;
pub(crate) use self::image_repository::{ImageFilter, ImageRepository};
pub(crate) use self::instance_state_store::InstanceStateStore;
#[cfg(test)]
pub(crate) use self::instance_state_store::MockInstanceStateStore;
pub(crate) use self::library_unit_of_work::LibraryUnitOfWork;
#[cfg(test)]
pub(crate) use self::login_attempt_limiter::MockLoginAttemptLimiter;
pub(crate) use self::login_attempt_limiter::{LoginAttemptKey, LoginAttemptLimiter};
pub(crate) use self::media_probe::MediaProbe;
#[cfg(test)]
pub(crate) use self::media_probe::MockMediaProbe;
#[cfg(test)]
pub(crate) use self::media_source::MockMediaSource;
pub(crate) use self::media_source::{MediaEntry, MediaSource};
#[cfg(test)]
pub(crate) use self::mime_type_repository::MockMimeTypeRepository;
pub(crate) use self::mime_type_repository::{MimeTypeFilter, MimeTypeRepository};
#[cfg(test)]
pub(crate) use self::movie_repository::MockMovieRepository;
pub(crate) use self::movie_repository::{MovieFilter, MovieRepository};
#[cfg(test)]
pub(crate) use self::music_album_repository::MockMusicAlbumRepository;
pub(crate) use self::music_album_repository::{
    MusicAlbumFilter, MusicAlbumRepository, MusicRecordingFilter,
};
#[cfg(test)]
pub(crate) use self::music_group_repository::MockMusicGroupRepository;
pub(crate) use self::music_group_repository::{MusicGroupFilter, MusicGroupRepository};
#[cfg(test)]
pub(crate) use self::music_metadata_provider::MockMusicMetadataProvider;
pub(crate) use self::music_metadata_provider::MusicMetadataProvider;
#[cfg(test)]
pub(crate) use self::music_playlist_repository::MockMusicPlaylistRepository;
pub(crate) use self::music_playlist_repository::{MusicPlaylistFilter, MusicPlaylistRepository};
#[cfg(test)]
pub(crate) use self::password_generator::MockPasswordGenerator;
pub(crate) use self::password_generator::PasswordGenerator;
#[cfg(test)]
pub(crate) use self::password_hasher::MockPasswordHasher;
pub(crate) use self::password_hasher::PasswordHasher;
#[cfg(test)]
pub(crate) use self::resource_repository::MockResourceRepository;
pub(crate) use self::resource_repository::{NewResource, ResourceFilter, ResourceRepository};
#[cfg(test)]
pub(crate) use self::secret_generator::MockSecretGenerator;
pub(crate) use self::secret_generator::SecretGenerator;
#[cfg(test)]
pub(crate) use self::series_repository::MockSeriesRepository;
pub(crate) use self::series_repository::{EpisodeFilter, SeriesFilter, SeriesRepository};
#[cfg(test)]
pub(crate) use self::setup_attempt_limiter::MockSetupAttemptLimiter;
pub(crate) use self::setup_attempt_limiter::SetupAttemptLimiter;
#[cfg(test)]
pub(crate) use self::setup_grant_repository::MockSetupGrantRepository;
pub(crate) use self::setup_grant_repository::SetupGrantRepository;
#[cfg(test)]
pub(crate) use self::token_provider::MockTokenProvider;
pub(crate) use self::token_provider::{IssuedToken, TokenProvider};
pub(crate) use self::unit_of_work::{UnitOfWork, UnitOfWorkFactory};
#[cfg(test)]
pub(crate) use self::upload_repository::MockUploadRepository;
pub(crate) use self::upload_repository::{UploadFilter, UploadRepository};
#[cfg(test)]
pub(crate) use self::user_repository::MockUserRepository;
pub(crate) use self::user_repository::{UserFilter, UserRepository};
pub(crate) use self::user_unit_of_work::UserUnitOfWork;
#[cfg(test)]
pub(crate) use self::video_metadata_provider::MockVideoMetadataProvider;
pub(crate) use self::video_metadata_provider::VideoMetadataProvider;
#[cfg(test)]
pub(crate) use self::video_repository::MockVideoRepository;
pub(crate) use self::video_repository::{VideoFilter, VideoRepository};
