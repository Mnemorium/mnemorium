//! The domain model types.

mod action;
mod artwork;
mod asset;
mod asset_scope;
mod audio;
mod configuration;
mod credential;
mod episode;
mod external_ref;
mod file;
mod gallery;
mod gallery_item;
mod genre;
mod grant;
mod image;
mod instance_state;
mod integrity_hash;
mod media_metadata;
mod media_query;
mod mime_type;
mod movie;
mod music_album;
mod music_candidate;
mod music_group;
mod music_medium;
mod music_metadata;
mod music_playlist;
mod music_query;
mod music_recording;
mod partial_configuration;
mod principal;
mod resource;
mod role;
mod season;
mod series;
mod setup_grant;
mod upload;
mod user;
mod video;
mod video_candidate;

pub(crate) use self::action::Action;
pub(crate) use self::artwork::Artwork;
pub(crate) use self::asset::{AssetOwner, ProtectedResource};
pub(crate) use self::asset_scope::AssetScope;
#[cfg(test)]
pub(crate) use self::audio::AudioError;
pub(crate) use self::audio::{Audio, ProbedAudio};
pub(crate) use self::configuration::{
    Asset, AssetUpload, ClientIpHeader, Configuration, Jwt, Library, LibraryMetadata,
    LibraryStartup, Logging, MusicProvider, MusicProviders, Persistence, ProviderId, RateLimit,
    RateLimitError, RootAdminSetup, Rotation, Security, Sqlite3, VideoProvider, VideoProviders,
    parse_trusted_proxies,
};
#[cfg(feature = "test-seed")]
pub(crate) use self::configuration::{Seed, SeedProfile};
pub(crate) use self::credential::Credential;
#[cfg(test)]
pub(crate) use self::credential::CredentialError;
pub(crate) use self::episode::{Episode, EpisodeIndex};
pub(crate) use self::external_ref::ExternalRef;
#[cfg(test)]
pub(crate) use self::file::FileError;
pub(crate) use self::file::{File, Origin};
pub(crate) use self::gallery::Gallery;
pub(crate) use self::gallery_item::{GalleryItem, GalleryItemMedia};
pub(crate) use self::genre::Genre;
pub(crate) use self::grant::{ChildKind, Grant, GrantEffect};
pub(crate) use self::image::{Image, Orientation, ProbedImage};
#[cfg(test)]
pub(crate) use self::instance_state::InstanceStateError;
pub(crate) use self::instance_state::{InstanceState, SECRET_HEX_LENGTH};
pub(crate) use self::integrity_hash::{DIGEST_HEX_LENGTH, IntegrityHash, IntegrityHashError};
pub(crate) use self::media_metadata::MediaMetadata;
#[cfg(test)]
pub(crate) use self::media_query::MediaQueryError;
pub(crate) use self::media_query::{EpisodePosition, MediaQuery, VideoKind};
pub(crate) use self::mime_type::MimeType;
pub(crate) use self::movie::Movie;
pub(crate) use self::music_album::{MusicAlbum, ProductionType};
pub(crate) use self::music_candidate::{MusicCandidate, MusicTarget};
pub(crate) use self::music_group::MusicGroup;
pub(crate) use self::music_medium::{MediumIndex, MusicMedium};
pub(crate) use self::music_metadata::{
    ArtistCredit, Edition, MediumFormat, MediumSummary, MusicMetadata, ReleaseStatus,
};
pub(crate) use self::music_playlist::{MusicPlaylist, MusicPlaylistError};
#[cfg(test)]
pub(crate) use self::music_query::MusicQueryError;
pub(crate) use self::music_query::{MusicKind, MusicQuery};
pub(crate) use self::music_recording::{MusicRecording, MusicRecordingError, TrackIndex};
#[cfg(feature = "test-seed")]
pub(crate) use self::partial_configuration::PartialSeed;
pub(crate) use self::partial_configuration::{
    PartialAsset, PartialAssetUpload, PartialConfiguration, PartialJwt, PartialLibrary,
    PartialLogging, PartialPersistence, PartialRateLimit, PartialRootAdminSetup, PartialSecurity,
    PartialSqlite3,
};
#[cfg(test)]
pub(crate) use self::partial_configuration::{
    PartialLibraryMetadata, PartialLibraryStartup, PartialMusicProvider, PartialMusicProviders,
    PartialVideoMetadata, PartialVideoProvider,
};
pub(crate) use self::principal::Principal;
pub(crate) use self::resource::{
    MAX_AUTHORIZATION_DEPTH, RelationSource, Resource, ResourceAccess, ResourceKind, ResourceRef,
    ResourceRelationKind, Visibility,
};
pub(crate) use self::role::ResourceRole;
pub(crate) use self::season::{Season, SeasonIndex};
pub(crate) use self::series::Series;
pub(crate) use self::setup_grant::{SETUP_GRANT_ID, SetupGrant};
#[cfg(test)]
pub(crate) use self::upload::MAX_FILE_NAME_BYTES;
pub(crate) use self::upload::{ChunkBitmap, MAX_TOTAL_CHUNKS, Upload, UploadError};
#[cfg(test)]
pub(crate) use self::user::UserError;
pub(crate) use self::user::{Role, User};
pub(crate) use self::video::{ProbedVideo, ScanType, Video};
pub(crate) use self::video_candidate::{Candidate, Target};
