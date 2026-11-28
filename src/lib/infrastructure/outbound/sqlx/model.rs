//! The SQLite row models.

#![allow(
    clippy::struct_field_names,
    reason = "STY-SQL-008 names each primary key `<table>_id`, so the field repeats the struct's name"
)]

mod asset_scope;
mod audio;
mod credential;
mod file;
mod gallery;
mod gallery_item;
mod image;
mod movie;
mod music_album;
mod music_group;
mod music_playlist;
mod resource;
mod series;
mod setup_grant;
mod upload;
mod user;
mod video;

pub(crate) use self::asset_scope::{asset_scope_token, parse_asset_scope};
pub(crate) use self::audio::Audio;
pub(crate) use self::credential::Credential;
pub(crate) use self::file::{File, FileWithOwner};
pub(crate) use self::gallery::Gallery;
pub(crate) use self::gallery_item::{GalleryItem, GalleryItemDetail};
pub(crate) use self::image::{Image, Orientation};
pub(crate) use self::movie::MovieRow;
pub(crate) use self::music_album::{MusicAlbumRow, MusicAlbumSummaryRow, MusicMediumTrackCountRow};
pub(crate) use self::music_group::MusicGroupRow;
pub(crate) use self::music_playlist::MusicPlaylistRow;
pub(crate) use self::resource::{GrantRow, RelationEdgeRow, RelationRow, ResourceRow};
pub(crate) use self::series::SeriesRow;
pub(crate) use self::setup_grant::SetupGrant;
pub(crate) use self::upload::Upload;
pub(crate) use self::user::{Role, User};
pub(crate) use self::video::{ScanType, Video, parse_scan_type};
