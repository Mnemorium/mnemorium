//! The `library` handler module: its routes and the representations shared by its handlers.

mod delete_gallery;
mod delete_gallery_item;
mod delete_playlist;
mod delete_playlist_track;
mod get_album;
mod get_album_list;
mod get_album_medium;
mod get_album_track;
mod get_album_track_list;
mod get_gallery;
mod get_gallery_item;
mod get_gallery_item_list;
mod get_gallery_list;
mod get_movie;
mod get_movie_identify;
mod get_movie_identify_metadata;
mod get_movie_list;
mod get_music_group;
mod get_music_group_list;
mod get_music_identify;
mod get_music_identify_metadata;
mod get_playlist;
mod get_playlist_list;
mod get_playlist_track;
mod get_playlist_track_list;
mod get_series;
mod get_series_episode;
mod get_series_episode_list;
mod get_series_identify;
mod get_series_identify_metadata;
mod get_series_list;
mod get_series_season;
mod patch_album;
mod patch_album_track;
mod patch_movie;
mod patch_music_group;
mod patch_playlist;
mod patch_series;
mod patch_series_episode;
mod patch_series_season;
mod post_album;
mod post_album_apply;
mod post_gallery;
mod post_gallery_item;
mod post_movie;
mod post_movie_apply;
mod post_music_group;
mod post_playlist;
mod post_series;
mod post_series_apply;
mod post_series_episode_apply;
mod put_album_medium;
mod put_album_track;
mod put_playlist_track;
mod put_series_episode;
mod put_series_season;

pub(crate) use self::get_album_list::ListAlbumsQuery;
pub(crate) use self::get_movie_list::ListMoviesQuery;
pub(crate) use self::get_music_group_list::ListMusicGroupsQuery;
pub(crate) use self::get_playlist_list::ListPlaylistsQuery;
pub(crate) use self::get_series_list::ListSeriesQuery;

use axum::middleware;
use chrono::{NaiveDate, NaiveDateTime};
use serde::{Deserialize, Serialize};
use tracing::warn;
use utoipa::ToSchema;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::application::FieldUpdate;
use crate::application::port::{
    AddGalleryItemResponse, ApplyMovieError, ApplyMusicAlbumError, ApplySeriesEpisodeError,
    ApplySeriesError, CreateGalleryResponse, CreateMovieError, CreateMusicAlbumError,
    CreateMusicGroupError, CreatePlaylistError, CreateSeriesError, DeletePlaylistError,
    GalleryItemSummary, GetAlbumError, GetAlbumMediumError, GetAlbumMediumResponse,
    GetAlbumResponse as GetAlbumResponseData, GetAlbumTrackError, GetAlbumTrackResponse,
    GetGalleryItemResponse, GetGalleryResponse as GetGalleryResponseData, GetMovieError,
    GetMovieResponse as GetMovieResponseData, GetMusicGroupError,
    GetMusicGroupResponse as GetMusicGroupResponseData, GetPlaylistError, GetPlaylistTrackError,
    GetSeriesEpisodeError, GetSeriesEpisodeResponse, GetSeriesError,
    GetSeriesResponse as GetSeriesResponseData, GetSeriesSeasonError, GetSeriesSeasonResponse,
    IdentifyMusicError, IdentifyVideoError, ListAlbumTracksError, ListAlbumTracksItem,
    ListAlbumsError, ListAlbumsItem, ListGalleriesItem, ListMoviesError, ListMoviesItem,
    ListMusicGroupsError, ListMusicGroupsItem, ListPlaylistsError, ListPlaylistsItem,
    ListSeriesEpisodesError, ListSeriesEpisodesItem, ListSeriesError, ListSeriesItem,
    PatchAlbumTrackError, PutAlbumMediumError, PutAlbumTrackError, PutSeriesEpisodeError,
    PutSeriesSeasonError, RemovePlaylistTrackError, ReorderPlaylistTracksError,
    ResolveMusicMetadataError, ResolveVideoMetadataError, UpdateMovieError, UpdateMusicAlbumError,
    UpdateMusicGroupError, UpdatePlaylistError, UpdateSeriesEpisodeError, UpdateSeriesError,
    UpdateSeriesSeasonError,
};
use crate::domain::NumericID;
use crate::domain::model::{
    ArtistCredit, Candidate, Episode, ExternalRef, GalleryItemMedia, MediaMetadata, MediumFormat,
    MediumSummary, Movie, MusicAlbum, MusicKind, MusicPlaylist, MusicRecording, ProductionType,
    ScanType, Series, Video, VideoKind,
};
use crate::infrastructure::inbound::rest::handler::TIMESTAMP_FORMAT;
use crate::infrastructure::inbound::rest::handler::asset::asset_image_href;
use crate::infrastructure::inbound::rest::middleware::authenticate;
use crate::infrastructure::inbound::rest::{ApiError, AppState, Link, SelfLinks};
use crate::infrastructure::outbound::jwt::JwtTokenProvider;

pub(crate) const DATE_FORMAT: &str = "%Y-%m-%d";

#[derive(Debug, Clone, Copy, serde::Deserialize, serde::Serialize, utoipa::ToSchema)]
#[schema(description = "The video metadata providers the video routes serve (`REQ-API-018`).")]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub(crate) enum VideoProviderRequest {
    Omdb,
    Tmdb,
}

#[derive(Debug, Clone, Copy, serde::Deserialize, serde::Serialize, utoipa::ToSchema)]
#[schema(description = "Kind of music work a query or a route names (`REQ-API-018`).")]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub(crate) enum MusicKindRequest {
    Album,
    Recording,
    Release,
}

impl From<MusicKindRequest> for MusicKind {
    fn from(kind: MusicKindRequest) -> Self {
        match kind {
            MusicKindRequest::Album => Self::Album,
            MusicKindRequest::Recording => Self::Recording,
            MusicKindRequest::Release => Self::Release,
        }
    }
}

#[derive(Debug, Clone, Copy, serde::Deserialize, serde::Serialize, utoipa::ToSchema)]
#[schema(description = "The music metadata provider the music routes serve (`REQ-API-018`).")]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub(crate) enum MusicProviderRequest {
    MusicBrainz,
}

#[derive(Debug, Clone, Copy, serde::Deserialize, utoipa::ToSchema)]
#[schema(description = "A production type named by an album create or update body.")]
#[non_exhaustive]
pub(crate) enum ProductionTypeRequest {
    #[serde(rename = "COMPILATION")]
    Compilation,
    #[serde(rename = "DEMO")]
    Demo,
    #[serde(rename = "DJMIX")]
    DjMix,
    #[serde(rename = "LIVE")]
    Live,
    #[serde(rename = "MIXTAPE")]
    Mixtape,
    #[serde(rename = "REMIX")]
    Remix,
    #[serde(rename = "SOUNDTRACK")]
    Soundtrack,
    #[serde(rename = "STUDIO")]
    Studio,
}

impl From<ProductionTypeRequest> for ProductionType {
    fn from(production_type: ProductionTypeRequest) -> Self {
        match production_type {
            ProductionTypeRequest::Compilation => Self::Compilation,
            ProductionTypeRequest::Demo => Self::Demo,
            ProductionTypeRequest::DjMix => Self::DjMix,
            ProductionTypeRequest::Live => Self::Live,
            ProductionTypeRequest::Mixtape => Self::Mixtape,
            ProductionTypeRequest::Remix => Self::Remix,
            ProductionTypeRequest::Soundtrack => Self::Soundtrack,
            ProductionTypeRequest::Studio => Self::Studio,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
#[schema(
    description = "HAL links exposed by a gallery representation.\n\nThe `self` link addresses the gallery; the `items` link exposes the alias\npath where its items are served."
)]
#[non_exhaustive]
pub(crate) struct GalleryLinks {
    pub items: Link,
    #[serde(rename = "self")]
    pub self_link: Link,
}

impl GalleryLinks {
    #[must_use]
    fn for_gallery(gallery_id: NumericID) -> Self {
        Self {
            items: Link::new(&format!("/api/v1/library/gallery/{gallery_id}/item")),
            self_link: Link::new(&format!("/api/v1/library/gallery/{gallery_id}")),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[schema(description = "Kind of the single medium a gallery item references.")]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub(crate) enum GalleryItemType {
    Image,
    Video,
}

impl GalleryItemType {
    #[must_use]
    pub(crate) fn from_wire(value: &str) -> Option<Self> {
        match value {
            "image" => Some(Self::Image),
            "video" => Some(Self::Video),
            _ => None,
        }
    }

    #[must_use]
    pub(crate) fn media(self, media_id: NumericID) -> GalleryItemMedia {
        match self {
            Self::Image => GalleryItemMedia::Image(media_id),
            Self::Video => GalleryItemMedia::Video(media_id),
        }
    }
}

impl From<GalleryItemMedia> for GalleryItemType {
    fn from(media: GalleryItemMedia) -> Self {
        match media {
            GalleryItemMedia::Image(_) => Self::Image,
            GalleryItemMedia::Video(_) => Self::Video,
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(description = "One item of a gallery, without the metadata of its medium.")]
#[non_exhaustive]
pub(crate) struct GalleryItemResponse {
    #[schema(format = "date-time")]
    pub added_at: String,
    pub file_id: NumericID,
    pub id: NumericID,
    #[serde(rename = "_links")]
    pub links: SelfLinks,
    pub media_id: NumericID,
    #[serde(rename = "type")]
    pub media_type: GalleryItemType,
    pub name: String,
}

impl From<&GalleryItemSummary> for GalleryItemResponse {
    fn from(summary: &GalleryItemSummary) -> Self {
        let gallery_id = summary.gallery_id();
        let item_id = summary.gallery_item_id();
        Self {
            added_at: format_timestamp(summary.added_at()),
            file_id: summary.file_id(),
            id: item_id,
            links: SelfLinks::new(&gallery_item_self_href(gallery_id, item_id)),
            media_id: summary.media().media_id(),
            media_type: GalleryItemType::from(summary.media()),
            name: summary.name().to_owned(),
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(description = "Detailed item of a gallery, returned by the item endpoints.")]
#[non_exhaustive]
pub(crate) struct GalleryItemDetailResponse {
    #[schema(format = "date-time")]
    pub added_at: String,
    pub file_id: NumericID,
    pub id: NumericID,
    #[serde(rename = "_links")]
    pub links: SelfLinks,
    pub media_id: NumericID,
    #[serde(rename = "type")]
    pub media_type: GalleryItemType,
    pub name: String,
}

impl GalleryItemDetailResponse {
    fn new(
        gallery_id: NumericID,
        item_id: NumericID,
        media: GalleryItemMedia,
        file_id: NumericID,
        name: String,
        added_at: NaiveDateTime,
    ) -> Self {
        Self {
            added_at: format_timestamp(added_at),
            file_id,
            id: item_id,
            links: SelfLinks::new(&gallery_item_self_href(gallery_id, item_id)),
            media_id: media.media_id(),
            media_type: GalleryItemType::from(media),
            name,
        }
    }
}

impl From<GetGalleryItemResponse> for GalleryItemDetailResponse {
    fn from(response: GetGalleryItemResponse) -> Self {
        Self::new(
            response.gallery_id(),
            response.gallery_item_id(),
            response.media(),
            response.file_id(),
            response.name().to_owned(),
            response.added_at(),
        )
    }
}

impl From<AddGalleryItemResponse> for GalleryItemDetailResponse {
    fn from(response: AddGalleryItemResponse) -> Self {
        Self::new(
            response.gallery_id(),
            response.gallery_item_id(),
            response.media(),
            response.file_id(),
            response.name().to_owned(),
            response.added_at(),
        )
    }
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(
    description = "Gallery returned by a successful lookup or creation.\n\nOn a collection listing, `items` stays empty and `item_count` communicates\nthe size of the gallery."
)]
#[non_exhaustive]
pub(crate) struct GalleryResponse {
    #[schema(format = "date-time")]
    pub created_at: String,
    pub id: NumericID,
    pub is_public: bool,
    pub item_count: usize,
    pub items: Vec<GalleryItemResponse>,
    #[schema(format = "date-time")]
    pub last_modified_at: String,
    #[serde(rename = "_links")]
    pub links: GalleryLinks,
    pub name: String,
    pub owner_id: Option<NumericID>,
}

impl From<CreateGalleryResponse> for GalleryResponse {
    fn from(response: CreateGalleryResponse) -> Self {
        Self {
            created_at: format_timestamp(response.created_at()),
            id: response.gallery_id(),
            is_public: response.is_public(),
            item_count: 0,
            items: Vec::new(),
            last_modified_at: format_timestamp(response.last_modified_at()),
            links: GalleryLinks::for_gallery(response.gallery_id()),
            name: response.name().to_owned(),
            owner_id: Some(response.user_id()),
        }
    }
}

impl From<ListGalleriesItem> for GalleryResponse {
    fn from(item: ListGalleriesItem) -> Self {
        Self {
            created_at: format_timestamp(item.created_at()),
            id: item.gallery_id(),
            is_public: item.is_public(),
            item_count: item.item_count(),
            items: Vec::new(),
            last_modified_at: format_timestamp(item.last_modified_at()),
            links: GalleryLinks::for_gallery(item.gallery_id()),
            name: item.name().to_owned(),
            owner_id: item.user_id(),
        }
    }
}

impl From<GetGalleryResponseData> for GalleryResponse {
    fn from(response: GetGalleryResponseData) -> Self {
        Self {
            created_at: format_timestamp(response.created_at()),
            id: response.gallery_id(),
            is_public: response.is_public(),
            item_count: response.item_count(),
            items: response
                .items()
                .iter()
                .map(GalleryItemResponse::from)
                .collect(),
            last_modified_at: format_timestamp(response.last_modified_at()),
            links: GalleryLinks::for_gallery(response.gallery_id()),
            name: response.name().to_owned(),
            owner_id: response.user_id(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
#[schema(
    description = "HAL links exposed by a music album representation.\n\nThe `self` link addresses the album; the album's mediums are embedded in the\nrepresentation and each medium carries its own links. A cover is exposed as\nthe `cover` link when the album stores artwork, and the group the album\nbelongs to is exposed as the `group` link."
)]
#[non_exhaustive]
pub(crate) struct AlbumLinks {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cover: Option<Link>,
    pub group: Link,
    #[serde(rename = "self")]
    pub self_link: Link,
}

impl AlbumLinks {
    #[must_use]
    fn for_album(
        album_id: NumericID,
        cover_image_id: Option<NumericID>,
        music_group_id: NumericID,
    ) -> Self {
        Self {
            cover: cover_image_id.map(|image_id| Link::new(&asset_image_href(image_id))),
            group: Link::new(&format!("/api/v1/library/music/group/{music_group_id}")),
            self_link: Link::new(&format!("/api/v1/library/music/album/{album_id}")),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
#[schema(
    description = "HAL links exposed by a music medium representation.\n\nThe `self` link addresses the medium, the `album` link the album that holds\nit, and the `tracks` link the medium's track collection."
)]
#[non_exhaustive]
pub(crate) struct MediumLinks {
    pub album: Link,
    #[serde(rename = "self")]
    pub self_link: Link,
    pub tracks: Link,
}

impl MediumLinks {
    #[must_use]
    fn for_medium(album_id: NumericID, medium_index: u8) -> Self {
        Self {
            album: Link::new(&format!("/api/v1/library/music/album/{album_id}")),
            self_link: Link::new(&format!(
                "/api/v1/library/music/album/{album_id}/medium/{medium_index}"
            )),
            tracks: Link::new(&format!(
                "/api/v1/library/music/album/{album_id}/medium/{medium_index}/track"
            )),
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(description = "One medium of a music album.")]
#[non_exhaustive]
pub(crate) struct MediumResponse {
    pub index: u8,
    #[serde(rename = "_links")]
    pub links: MediumLinks,
    #[serde(rename = "type")]
    pub medium_type: String,
    pub track_count: usize,
}

impl MediumResponse {
    #[must_use]
    pub(crate) fn new(
        album_id: NumericID,
        medium_index: u8,
        medium_type: String,
        track_count: usize,
    ) -> Self {
        Self {
            index: medium_index,
            links: MediumLinks::for_medium(album_id, medium_index),
            track_count,
            medium_type,
        }
    }
}

impl From<GetAlbumMediumResponse> for MediumResponse {
    fn from(response: GetAlbumMediumResponse) -> Self {
        Self::new(
            response.album_id(),
            response.medium_index(),
            response.medium_type().to_owned(),
            response.track_count(),
        )
    }
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
#[schema(
    description = "HAL links exposed by a music album collection representation.\n\nThe `self` link addresses the collection view the representation is about,\n`next` and `prev` navigate that same view when another page exists, and the\ntemplated `search` link exposes the collection filters. The active filter\nand the page size are carried into every link so a filtered or paginated\nlisting stays navigable."
)]
#[non_exhaustive]
pub(crate) struct AlbumListLinks {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next: Option<Link>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prev: Option<Link>,
    pub search: Link,
    #[serde(rename = "self")]
    pub self_link: Link,
}

impl AlbumListLinks {
    #[must_use]
    pub(crate) fn for_page(
        query: &ListAlbumsQuery,
        limit: usize,
        offset: usize,
        returned: usize,
        total: usize,
    ) -> Self {
        let next = (offset.saturating_add(returned) < total)
            .then(|| Link::new(&album_page_href(query, limit, offset.saturating_add(limit))));
        let prev = (offset > 0)
            .then(|| Link::new(&album_page_href(query, limit, offset.saturating_sub(limit))));
        Self {
            next,
            prev,
            search: Link::templated("/api/v1/library/music/album{?name,limit,offset}"),
            self_link: Link::new(&album_page_href(query, limit, offset)),
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(description = "One album of a catalog listing: its identifier, name and cover.")]
#[non_exhaustive]
pub(crate) struct AlbumSummary {
    pub cover_image_id: Option<NumericID>,
    pub id: NumericID,
    #[serde(rename = "_links")]
    pub links: AlbumLinks,
    pub name: String,
}

impl From<&ListAlbumsItem> for AlbumSummary {
    fn from(item: &ListAlbumsItem) -> Self {
        Self {
            cover_image_id: item.cover_image_id(),
            id: item.album_id(),
            links: AlbumLinks::for_album(
                item.album_id(),
                item.cover_image_id(),
                item.music_group_id(),
            ),
            name: item.name().to_owned(),
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(description = "The partial album representations embedded in a catalog page.")]
#[non_exhaustive]
pub(crate) struct AlbumEmbedded {
    pub items: Vec<AlbumSummary>,
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(description = "Music albums matching the requested filters.")]
#[non_exhaustive]
pub(crate) struct AlbumListResponse {
    #[serde(rename = "_embedded")]
    pub embedded: AlbumEmbedded,
    #[serde(rename = "_links")]
    pub links: AlbumListLinks,
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(description = "A music album representation.")]
#[non_exhaustive]
pub(crate) struct AlbumResponse {
    pub cover_image_id: Option<NumericID>,
    pub genres: Vec<String>,
    pub id: NumericID,
    #[serde(rename = "_links")]
    pub links: AlbumLinks,
    pub mediums: Vec<MediumResponse>,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub production_type: Option<String>,
    #[schema(format = "date")]
    pub release_date: Option<String>,
    pub track_count: usize,
}

impl From<&ListAlbumsItem> for AlbumResponse {
    fn from(item: &ListAlbumsItem) -> Self {
        Self {
            cover_image_id: item.cover_image_id(),
            genres: item.genres().to_vec(),
            id: item.album_id(),
            links: AlbumLinks::for_album(
                item.album_id(),
                item.cover_image_id(),
                item.music_group_id(),
            ),
            mediums: item
                .mediums()
                .iter()
                .map(|medium| {
                    MediumResponse::new(
                        item.album_id(),
                        medium.medium_index(),
                        medium.medium_type().to_owned(),
                        medium.track_count(),
                    )
                })
                .collect(),
            name: item.name().to_owned(),
            production_type: item
                .production_type()
                .map(ProductionType::as_wire)
                .map(str::to_owned),
            release_date: item.release_date().map(format_date),
            track_count: item.track_count(),
        }
    }
}

impl From<&GetAlbumResponseData> for AlbumResponse {
    fn from(response: &GetAlbumResponseData) -> Self {
        Self {
            cover_image_id: response.cover_image_id(),
            genres: response.genres().to_vec(),
            id: response.album_id(),
            links: AlbumLinks::for_album(
                response.album_id(),
                response.cover_image_id(),
                response.music_group_id(),
            ),
            mediums: response
                .mediums()
                .iter()
                .map(|medium| {
                    MediumResponse::new(
                        response.album_id(),
                        medium.medium_index(),
                        medium.medium_type().to_owned(),
                        medium.track_count(),
                    )
                })
                .collect(),
            name: response.name().to_owned(),
            production_type: response
                .production_type()
                .map(ProductionType::as_wire)
                .map(str::to_owned),
            release_date: response.release_date().map(format_date),
            track_count: response.track_count(),
        }
    }
}

impl From<&MusicAlbum> for AlbumResponse {
    fn from(album: &MusicAlbum) -> Self {
        let track_count = album
            .mediums()
            .iter()
            .map(|medium| medium.tracks().len())
            .sum();
        Self {
            cover_image_id: album.cover_image_id(),
            genres: album.genre_ids().to_vec(),
            id: album.id(),
            links: AlbumLinks::for_album(
                album.id(),
                album.cover_image_id(),
                album.music_group_id(),
            ),
            mediums: album
                .mediums()
                .iter()
                .map(|medium| {
                    MediumResponse::new(
                        album.id(),
                        medium.index().index(),
                        medium.index().as_wire().to_owned(),
                        medium.tracks().len(),
                    )
                })
                .collect(),
            name: album.name().to_owned(),
            production_type: album
                .production_type()
                .map(ProductionType::as_wire)
                .map(str::to_owned),
            release_date: album.release_date().map(format_date),
            track_count,
        }
    }
}

impl MediumResponse {
    #[must_use]
    pub(crate) fn from_album(album: &MusicAlbum, medium_index: u8) -> Option<Self> {
        album
            .mediums()
            .iter()
            .find(|medium| medium.index().index() == medium_index)
            .map(|medium| {
                Self::new(
                    album.id(),
                    medium_index,
                    medium.index().as_wire().to_owned(),
                    medium.tracks().len(),
                )
            })
    }
}

impl TrackResponse {
    #[must_use]
    pub(crate) fn from_album(
        album: &MusicAlbum,
        medium_index: u8,
        track_index: u8,
    ) -> Option<Self> {
        let medium = album
            .mediums()
            .iter()
            .find(|medium| medium.index().index() == medium_index)?;
        let recording = medium
            .tracks()
            .iter()
            .find(|track| track.index().medium_index() == Some(track_index))?;
        Some(Self {
            album_id: album.id(),
            file_id: recording.file_id(),
            id: track_index,
            isrc_code: recording.isrc_code().map(str::to_owned),
            links: TrackLinks::for_track(album.id(), medium_index, track_index),
            medium_index,
            name: recording.name().map(str::to_owned),
            recording_id: recording.id(),
        })
    }
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
#[schema(
    description = "HAL links exposed by a music group representation.\n\nThe `self` link addresses the group and the `cover` link its artwork, when\nthe group stores one."
)]
#[non_exhaustive]
pub(crate) struct MusicGroupLinks {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cover: Option<Link>,
    #[serde(rename = "self")]
    pub self_link: Link,
}

impl MusicGroupLinks {
    #[must_use]
    fn for_group(group_id: NumericID, cover_image_id: Option<NumericID>) -> Self {
        Self {
            cover: cover_image_id.map(|image_id| Link::new(&asset_image_href(image_id))),
            self_link: Link::new(&format!("/api/v1/library/music/group/{group_id}")),
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(description = "A music group representation.")]
#[non_exhaustive]
pub(crate) struct MusicGroupResponse {
    pub cover_image_id: Option<NumericID>,
    pub id: NumericID,
    #[serde(rename = "_links")]
    pub links: MusicGroupLinks,
    pub name: String,
}

impl MusicGroupResponse {
    #[must_use]
    pub(crate) fn new(
        group_id: NumericID,
        name: String,
        cover_image_id: Option<NumericID>,
    ) -> Self {
        Self {
            cover_image_id,
            id: group_id,
            links: MusicGroupLinks::for_group(group_id, cover_image_id),
            name,
        }
    }
}

impl From<&ListMusicGroupsItem> for MusicGroupResponse {
    fn from(item: &ListMusicGroupsItem) -> Self {
        Self::new(
            item.group_id(),
            item.name().to_owned(),
            item.cover_image_id(),
        )
    }
}

impl From<&GetMusicGroupResponseData> for MusicGroupResponse {
    fn from(response: &GetMusicGroupResponseData) -> Self {
        Self::new(
            response.group_id(),
            response.name().to_owned(),
            response.cover_image_id(),
        )
    }
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
#[schema(
    description = "HAL links exposed by a music group collection representation.\n\nThe `self` link addresses the collection view the representation is about,\n`next` and `prev` navigate that same view when another page exists, and the\ntemplated `search` link exposes the collection filters. The active filter\nand the page size are carried into every link so a filtered or paginated\nlisting stays navigable."
)]
#[non_exhaustive]
pub(crate) struct MusicGroupListLinks {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next: Option<Link>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prev: Option<Link>,
    pub search: Link,
    #[serde(rename = "self")]
    pub self_link: Link,
}

impl MusicGroupListLinks {
    #[must_use]
    pub(crate) fn for_page(
        query: &ListMusicGroupsQuery,
        limit: usize,
        offset: usize,
        returned: usize,
        total: usize,
    ) -> Self {
        let next = (offset.saturating_add(returned) < total)
            .then(|| Link::new(&group_page_href(query, limit, offset.saturating_add(limit))));
        let prev = (offset > 0)
            .then(|| Link::new(&group_page_href(query, limit, offset.saturating_sub(limit))));
        Self {
            next,
            prev,
            search: Link::templated("/api/v1/library/music/group{?name,limit,offset}"),
            self_link: Link::new(&group_page_href(query, limit, offset)),
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(description = "The partial group representations embedded in a catalog page.")]
#[non_exhaustive]
pub(crate) struct MusicGroupEmbedded {
    pub items: Vec<MusicGroupResponse>,
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(description = "Music groups matching the requested filters.")]
#[non_exhaustive]
pub(crate) struct MusicGroupListResponse {
    #[serde(rename = "_embedded")]
    pub embedded: MusicGroupEmbedded,
    #[serde(rename = "_links")]
    pub links: MusicGroupListLinks,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
#[schema(
    description = "HAL links exposed by a music track representation.\n\nThe `self` link addresses the track, the `album` link the album that holds\nit, the `medium` link the medium that sequences it, and the `cover` link the\nartwork the recording reports."
)]
#[non_exhaustive]
pub(crate) struct TrackLinks {
    pub album: Link,
    pub medium: Link,
    #[serde(rename = "self")]
    pub self_link: Link,
}

impl TrackLinks {
    #[must_use]
    fn for_track(album_id: NumericID, medium_index: u8, track_index: u8) -> Self {
        Self {
            album: Link::new(&format!("/api/v1/library/music/album/{album_id}")),
            medium: Link::new(&format!(
                "/api/v1/library/music/album/{album_id}/medium/{medium_index}"
            )),
            self_link: Link::new(&format!(
                "/api/v1/library/music/album/{album_id}/medium/{medium_index}/track/{track_index}"
            )),
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(description = "Tracks of one music album.")]
#[non_exhaustive]
pub(crate) struct TrackListResponse {
    pub items: Vec<TrackResponse>,
    #[serde(rename = "_links")]
    pub links: SelfLinks,
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(description = "One music track of an album medium.")]
#[non_exhaustive]
pub(crate) struct TrackResponse {
    pub album_id: NumericID,
    pub file_id: NumericID,
    pub id: u8,
    pub isrc_code: Option<String>,
    #[serde(rename = "_links")]
    pub links: TrackLinks,
    pub medium_index: u8,
    pub name: Option<String>,
    pub recording_id: NumericID,
}

impl From<&ListAlbumTracksItem> for TrackResponse {
    fn from(item: &ListAlbumTracksItem) -> Self {
        Self {
            album_id: item.album_id(),
            file_id: item.file_id(),
            id: item.track_index(),
            isrc_code: item.isrc_code().map(str::to_owned),
            links: TrackLinks::for_track(item.album_id(), item.medium_index(), item.track_index()),
            medium_index: item.medium_index(),
            name: item.name().map(str::to_owned),
            recording_id: item.recording_id(),
        }
    }
}

impl From<GetAlbumTrackResponse> for TrackResponse {
    fn from(response: GetAlbumTrackResponse) -> Self {
        Self {
            album_id: response.album_id(),
            file_id: response.file_id(),
            id: response.track_index(),
            isrc_code: response.isrc_code().map(str::to_owned),
            links: TrackLinks::for_track(
                response.album_id(),
                response.medium_index(),
                response.track_index(),
            ),
            medium_index: response.medium_index(),
            name: response.name().map(str::to_owned),
            recording_id: response.recording_id(),
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(description = "One name a provider credits for an album, a release or a recording.")]
#[non_exhaustive]
pub(crate) struct ArtistCreditResponse {
    pub join_phrase: Option<String>,
    pub name: String,
}

impl ArtistCreditResponse {
    #[must_use]
    pub(crate) fn new(credit: &ArtistCredit) -> Self {
        Self {
            join_phrase: credit.join_phrase().map(str::to_owned),
            name: credit.name().to_owned(),
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(
    description = "Opaque reference to one item at a metadata provider.\n\nThe reference is provider-tagged: an identifier one provider issued means\nnothing to another, so every reference names the provider that owns it."
)]
#[non_exhaustive]
pub(crate) struct MusicReferenceResponse {
    pub id: String,
    pub provider: String,
}

impl MusicReferenceResponse {
    #[must_use]
    pub(crate) fn new(reference: &ExternalRef) -> Self {
        Self {
            id: reference.id().to_owned(),
            provider: reference.provider().as_str().to_owned(),
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(description = "One medium of an identified release.")]
#[non_exhaustive]
pub(crate) struct MusicMediumResponse {
    pub format: String,
    pub index: u32,
    pub track_count: u32,
}

impl MusicMediumResponse {
    #[must_use]
    pub(crate) fn new(medium: &MediumSummary) -> Self {
        let format = match medium.format() {
            MediumFormat::Cd => "CD".to_owned(),
            MediumFormat::Other(name) => name.clone(),
        };
        Self {
            format,
            index: medium.index(),
            track_count: medium.track_count(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
#[schema(
    description = "HAL links exposed by a film representation.\n\nThe `self` link addresses the film; the video is embedded in the\nrepresentation and carries no links of its own. A cover is exposed as the\n`cover` link when the film stores artwork."
)]
#[non_exhaustive]
pub(crate) struct MovieLinks {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cover: Option<Link>,
    #[serde(rename = "self")]
    pub self_link: Link,
}

impl MovieLinks {
    #[must_use]
    fn for_movie(movie_id: NumericID, cover_image_id: Option<NumericID>) -> Self {
        Self {
            cover: cover_image_id.map(|image_id| Link::new(&asset_image_href(image_id))),
            self_link: Link::new(&format!("/api/v1/library/movie/{movie_id}")),
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(description = "The video backing a film or an episode.")]
#[non_exhaustive]
pub(crate) struct VideoResponse {
    pub codec: String,
    pub duration_ms: f64,
    pub file_id: NumericID,
    pub height: i64,
    pub id: NumericID,
    pub scan_type: ScanType,
    pub width: i64,
}

impl From<&Video> for VideoResponse {
    fn from(video: &Video) -> Self {
        Self {
            codec: video.codec().to_owned(),
            duration_ms: video.duration_ms(),
            file_id: video.file_id(),
            height: video.height(),
            id: video.id(),
            scan_type: video.scan_type(),
            width: video.width(),
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(description = "An opaque provider reference.")]
#[non_exhaustive]
pub(crate) struct VideoReferenceResponse {
    pub id: String,
    pub provider: String,
}

impl VideoReferenceResponse {
    #[must_use]
    pub(crate) fn new(reference: &ExternalRef) -> Self {
        Self {
            id: reference.id().to_owned(),
            provider: reference.provider().as_str().to_owned(),
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(description = "One video candidate the provider reported, shaped by its kind.")]
#[serde(tag = "kind", rename_all = "lowercase")]
#[non_exhaustive]
pub(crate) enum VideoCandidateResponse {
    Movie {
        reference: VideoReferenceResponse,
        title: String,
        year: Option<u32>,
    },
    Series {
        reference: VideoReferenceResponse,
        title: String,
        year: Option<u32>,
    },
}

impl From<&Candidate> for VideoCandidateResponse {
    fn from(candidate: &Candidate) -> Self {
        let reference = VideoReferenceResponse::new(candidate.reference());
        let title = candidate.title().to_owned();
        let year = candidate.year();
        match candidate.kind() {
            VideoKind::Movie => Self::Movie {
                reference,
                title,
                year,
            },
            VideoKind::Series => Self::Series {
                reference,
                title,
                year,
            },
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(
    description = "Candidates the configured provider reported, in its order.\n\n`available` tells a configured provider apart from no provider at all: an\nempty `items` list is a search that ran and found nothing, while\n`available: false` is a surface the system cannot offer."
)]
#[non_exhaustive]
pub(crate) struct VideoCandidateListResponse {
    pub available: bool,
    pub items: Vec<VideoCandidateResponse>,
    #[serde(rename = "_links")]
    pub links: SelfLinks,
}

impl VideoCandidateListResponse {
    #[must_use]
    pub(crate) fn new(href: &str, candidates: &[Candidate]) -> Self {
        Self {
            links: SelfLinks::new(href),
            available: true,
            items: candidates
                .iter()
                .map(VideoCandidateResponse::from)
                .collect(),
        }
    }

    #[must_use]
    pub(crate) fn unavailable(href: &str) -> Self {
        Self {
            links: SelfLinks::new(href),
            available: false,
            items: Vec::new(),
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(description = "The provider-independent metadata document of an identified video work.")]
#[serde(tag = "kind", rename_all = "lowercase")]
#[non_exhaustive]
pub(crate) enum VideoMetadataResponse {
    Episode {
        #[schema(format = "date")]
        air_date: Option<String>,
        episode: u32,
        plot: String,
        season: u32,
        title: String,
    },
    Movie {
        country_of_origin: Option<String>,
        genres: Vec<String>,
        plot: String,
        #[schema(format = "date")]
        release_date: Option<String>,
        title: String,
    },
    Series {
        country_of_origin: Option<String>,
        #[schema(format = "date")]
        first_air_date: Option<String>,
        genres: Vec<String>,
        plot: String,
        title: String,
    },
}

impl From<&MediaMetadata> for VideoMetadataResponse {
    fn from(metadata: &MediaMetadata) -> Self {
        match metadata {
            MediaMetadata::Episode {
                air_date,
                episode,
                plot,
                season,
                title,
                ..
            } => Self::Episode {
                air_date: air_date.map(format_date),
                episode: *episode,
                plot: plot.clone(),
                season: *season,
                title: title.clone(),
            },
            MediaMetadata::Movie {
                country_of_origin,
                genres,
                plot,
                release_date,
                title,
                ..
            } => Self::Movie {
                country_of_origin: country_of_origin.clone(),
                genres: genres
                    .iter()
                    .map(|genre| genre.as_str().to_owned())
                    .collect(),
                plot: plot.clone(),
                release_date: release_date.map(format_date),
                title: title.clone(),
            },
            MediaMetadata::Series {
                country_of_origin,
                first_air_date,
                genres,
                plot,
                title,
                ..
            } => Self::Series {
                country_of_origin: country_of_origin.clone(),
                first_air_date: first_air_date.map(format_date),
                genres: genres
                    .iter()
                    .map(|genre| genre.as_str().to_owned())
                    .collect(),
                plot: plot.clone(),
                title: title.clone(),
            },
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(
    description = "The metadata document of one identified work, when one is available.\n\n`available` tells a configured provider apart from no provider at all, so a\nclient does not read an unconfigured system as a provider that could not\nresolve the reference."
)]
#[non_exhaustive]
pub(crate) struct VideoMetadataDocumentResponse {
    pub available: bool,
    #[serde(rename = "_links")]
    pub links: SelfLinks,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<VideoMetadataResponse>,
}

impl VideoMetadataDocumentResponse {
    #[must_use]
    pub(crate) fn new(href: &str, metadata: &MediaMetadata) -> Self {
        Self {
            links: SelfLinks::new(href),
            available: true,
            metadata: Some(VideoMetadataResponse::from(metadata)),
        }
    }

    #[must_use]
    pub(crate) fn unavailable(href: &str) -> Self {
        Self {
            links: SelfLinks::new(href),
            available: false,
            metadata: None,
        }
    }
}

#[derive(Debug, Deserialize, ToSchema)]
#[schema(description = "A provider reference in a video metadata apply body.")]
#[non_exhaustive]
pub(crate) struct VideoApplyReferenceRequest {
    #[schema(example = "27205")]
    pub id: String,
    #[schema(value_type = VideoProviderRequest, example = "tmdb")]
    pub provider: String,
}

#[derive(Debug, Deserialize, ToSchema)]
#[schema(description = "Payload to apply external metadata to a video catalogue entity.")]
#[non_exhaustive]
pub(crate) struct VideoApplyRequest {
    pub reference: VideoApplyReferenceRequest,
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(description = "A film representation.")]
#[non_exhaustive]
pub(crate) struct MovieResponse {
    pub country_of_origin: Option<String>,
    pub cover_image_id: Option<NumericID>,
    pub genres: Vec<String>,
    pub id: NumericID,
    #[serde(rename = "_links")]
    pub links: MovieLinks,
    pub name: String,
    pub plot: String,
    #[schema(format = "date")]
    pub release_date: Option<String>,
    pub video: VideoResponse,
}

impl From<&ListMoviesItem> for MovieResponse {
    fn from(item: &ListMoviesItem) -> Self {
        Self {
            cover_image_id: item.cover_image_id(),
            country_of_origin: item.country_of_origin().map(str::to_owned),
            genres: item.genre_ids().to_vec(),
            id: item.id(),
            links: MovieLinks::for_movie(item.id(), item.cover_image_id()),
            name: item.name().to_owned(),
            plot: item.plot().to_owned(),
            release_date: item.release_date().map(format_date),
            video: VideoResponse::from(item.video()),
        }
    }
}

impl From<&GetMovieResponseData> for MovieResponse {
    fn from(response: &GetMovieResponseData) -> Self {
        Self {
            cover_image_id: response.cover_image_id(),
            country_of_origin: response.country_of_origin().map(str::to_owned),
            genres: response.genre_ids().to_vec(),
            id: response.id(),
            links: MovieLinks::for_movie(response.id(), response.cover_image_id()),
            name: response.name().to_owned(),
            plot: response.plot().to_owned(),
            release_date: response.release_date().map(format_date),
            video: VideoResponse::from(response.video()),
        }
    }
}

impl From<&Movie> for MovieResponse {
    fn from(movie: &Movie) -> Self {
        Self {
            cover_image_id: movie.cover_image_id(),
            country_of_origin: movie.country_of_origin().map(str::to_owned),
            genres: movie.genre_ids().to_vec(),
            id: movie.id(),
            links: MovieLinks::for_movie(movie.id(), movie.cover_image_id()),
            name: movie.name().to_owned(),
            plot: movie.plot().to_owned(),
            release_date: movie.release_date().map(format_date),
            video: VideoResponse::from(movie.video()),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
#[schema(
    description = "HAL links exposed by a film collection representation.\n\nThe `self` link addresses the collection view the representation is about,\n`next` and `prev` navigate that same view when another page exists, and the\ntemplated `search` link exposes the collection filters. The active filter\nand the page size are carried into every link so a filtered or paginated\nlisting stays navigable."
)]
#[non_exhaustive]
pub(crate) struct MovieListLinks {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next: Option<Link>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prev: Option<Link>,
    pub search: Link,
    #[serde(rename = "self")]
    pub self_link: Link,
}

impl MovieListLinks {
    #[must_use]
    pub(crate) fn for_page(
        query: &ListMoviesQuery,
        limit: usize,
        offset: usize,
        returned: usize,
        total: usize,
    ) -> Self {
        let next = (offset.saturating_add(returned) < total)
            .then(|| Link::new(&movie_page_href(query, limit, offset.saturating_add(limit))));
        let prev = (offset > 0)
            .then(|| Link::new(&movie_page_href(query, limit, offset.saturating_sub(limit))));
        Self {
            next,
            prev,
            search: Link::templated("/api/v1/library/movie{?name,limit,offset}"),
            self_link: Link::new(&movie_page_href(query, limit, offset)),
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(description = "One film of a catalog listing: its identifier, name and cover.")]
#[non_exhaustive]
pub(crate) struct MovieSummary {
    pub cover_image_id: Option<NumericID>,
    pub id: NumericID,
    #[serde(rename = "_links")]
    pub links: MovieLinks,
    pub name: String,
}

impl From<&ListMoviesItem> for MovieSummary {
    fn from(item: &ListMoviesItem) -> Self {
        Self {
            cover_image_id: item.cover_image_id(),
            id: item.id(),
            links: MovieLinks::for_movie(item.id(), item.cover_image_id()),
            name: item.name().to_owned(),
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(description = "The partial film representations embedded in a catalog page.")]
#[non_exhaustive]
pub(crate) struct MovieEmbedded {
    pub items: Vec<MovieSummary>,
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(description = "Films matching the requested filters.")]
#[non_exhaustive]
pub(crate) struct MovieListResponse {
    #[serde(rename = "_embedded")]
    pub embedded: MovieEmbedded,
    #[serde(rename = "_links")]
    pub links: MovieListLinks,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
#[schema(
    description = "HAL links exposed by a show representation.\n\nThe `self` link addresses the show; the seasons are embedded and each\nseason carries its own links. A cover is exposed as the `cover` link when\nthe show stores artwork."
)]
#[non_exhaustive]
pub(crate) struct SeriesLinks {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cover: Option<Link>,
    #[serde(rename = "self")]
    pub self_link: Link,
}

impl SeriesLinks {
    #[must_use]
    fn for_series(series_id: NumericID, cover_image_id: Option<NumericID>) -> Self {
        Self {
            cover: cover_image_id.map(|image_id| Link::new(&asset_image_href(image_id))),
            self_link: Link::new(&format!("/api/v1/library/series/{series_id}")),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
#[schema(
    description = "HAL links exposed by a season representation.\n\nThe `self` link addresses the season, the `series` link the show that holds\nit, and the `episodes` link the season's episode collection. A cover is\nexposed as the `cover` link when the season stores artwork."
)]
#[non_exhaustive]
pub(crate) struct SeriesSeasonLinks {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cover: Option<Link>,
    pub episodes: Link,
    #[serde(rename = "self")]
    pub self_link: Link,
    pub series: Link,
}

impl SeriesSeasonLinks {
    #[must_use]
    fn for_season(
        series_id: NumericID,
        season_index: u32,
        cover_image_id: Option<NumericID>,
    ) -> Self {
        Self {
            cover: cover_image_id.map(|image_id| Link::new(&asset_image_href(image_id))),
            episodes: Link::new(&format!(
                "/api/v1/library/series/{series_id}/season/{season_index}/episode"
            )),
            self_link: Link::new(&format!(
                "/api/v1/library/series/{series_id}/season/{season_index}"
            )),
            series: Link::new(&format!("/api/v1/library/series/{series_id}")),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
#[schema(
    description = "HAL links exposed by an episode representation.\n\nThe `self` link addresses the episode, the `series` link the show that holds\nit, and the `season` link the season that sequences it."
)]
#[non_exhaustive]
pub(crate) struct SeriesEpisodeLinks {
    pub season: Link,
    #[serde(rename = "self")]
    pub self_link: Link,
    pub series: Link,
}

impl SeriesEpisodeLinks {
    #[must_use]
    fn for_episode(series_id: NumericID, season_index: u32, episode_index: u32) -> Self {
        Self {
            season: Link::new(&format!(
                "/api/v1/library/series/{series_id}/season/{season_index}"
            )),
            self_link: Link::new(&format!(
                "/api/v1/library/series/{series_id}/season/{season_index}/episode/{episode_index}"
            )),
            series: Link::new(&format!("/api/v1/library/series/{series_id}")),
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(description = "One season of a show.")]
#[non_exhaustive]
pub(crate) struct SeasonResponse {
    pub cover_image_id: Option<NumericID>,
    pub episode_count: usize,
    pub index: u32,
    #[serde(rename = "_links")]
    pub links: SeriesSeasonLinks,
    pub name: Option<String>,
    pub series_id: NumericID,
}

impl SeasonResponse {
    #[must_use]
    pub(crate) fn new(
        series_id: NumericID,
        index: u32,
        name: Option<String>,
        episode_count: usize,
        cover_image_id: Option<NumericID>,
    ) -> Self {
        Self {
            cover_image_id,
            episode_count,
            index,
            links: SeriesSeasonLinks::for_season(series_id, index, cover_image_id),
            name,
            series_id,
        }
    }
}

impl From<&GetSeriesSeasonResponse> for SeasonResponse {
    fn from(response: &GetSeriesSeasonResponse) -> Self {
        Self::new(
            response.series_id(),
            response.index(),
            response.name().map(str::to_owned),
            response.episode_count(),
            response.cover_image_id(),
        )
    }
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(description = "A show representation: its metadata and season summaries.")]
#[non_exhaustive]
pub(crate) struct SeriesResponse {
    pub country_of_origin: Option<String>,
    pub cover_image_id: Option<NumericID>,
    #[schema(format = "date")]
    pub first_air_date: Option<String>,
    pub genres: Vec<String>,
    pub id: NumericID,
    #[serde(rename = "_links")]
    pub links: SeriesLinks,
    pub name: String,
    pub plot: String,
    pub seasons: Vec<SeasonResponse>,
}

impl From<&GetSeriesResponseData> for SeriesResponse {
    fn from(response: &GetSeriesResponseData) -> Self {
        Self {
            cover_image_id: response.cover_image_id(),
            country_of_origin: response.country_of_origin().map(str::to_owned),
            first_air_date: response.first_air_date().map(format_date),
            genres: response.genre_ids().to_vec(),
            id: response.id(),
            links: SeriesLinks::for_series(response.id(), response.cover_image_id()),
            name: response.name().to_owned(),
            plot: response.plot().to_owned(),
            seasons: response
                .seasons()
                .iter()
                .map(|season| {
                    SeasonResponse::new(
                        response.id(),
                        season.index(),
                        season.name().map(str::to_owned),
                        season.episode_count(),
                        season.cover_image_id(),
                    )
                })
                .collect(),
        }
    }
}

impl From<&Series> for SeriesResponse {
    fn from(series: &Series) -> Self {
        Self {
            cover_image_id: series.cover_image_id(),
            country_of_origin: series.country_of_origin().map(str::to_owned),
            first_air_date: series.first_air_date().map(format_date),
            genres: series.genre_ids().to_vec(),
            id: series.id(),
            links: SeriesLinks::for_series(series.id(), series.cover_image_id()),
            name: series.name().to_owned(),
            plot: series.plot().to_owned(),
            seasons: series
                .seasons()
                .iter()
                .map(|season| {
                    SeasonResponse::new(
                        series.id(),
                        season.index().value(),
                        season.name().map(str::to_owned),
                        season.episodes().len(),
                        season.cover_image_id(),
                    )
                })
                .collect(),
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(description = "One show of a listing: its identifier, name and cover.")]
#[non_exhaustive]
pub(crate) struct SeriesSummaryResponse {
    pub cover_image_id: Option<NumericID>,
    pub id: NumericID,
    #[serde(rename = "_links")]
    pub links: SeriesLinks,
    pub name: String,
}

impl From<&ListSeriesItem> for SeriesSummaryResponse {
    fn from(item: &ListSeriesItem) -> Self {
        Self {
            cover_image_id: item.cover_image_id(),
            id: item.id(),
            links: SeriesLinks::for_series(item.id(), item.cover_image_id()),
            name: item.name().to_owned(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
#[schema(
    description = "HAL links exposed by a show collection representation.\n\nThe `self` link addresses the collection view the representation is about,\n`next` and `prev` navigate that same view when another page exists, and the\ntemplated `search` link exposes the collection filters."
)]
#[non_exhaustive]
pub(crate) struct SeriesListLinks {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next: Option<Link>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prev: Option<Link>,
    pub search: Link,
    #[serde(rename = "self")]
    pub self_link: Link,
}

impl SeriesListLinks {
    #[must_use]
    pub(crate) fn for_page(
        query: &ListSeriesQuery,
        limit: usize,
        offset: usize,
        returned: usize,
        total: usize,
    ) -> Self {
        let next = (offset.saturating_add(returned) < total).then(|| {
            Link::new(&series_page_href(
                query,
                limit,
                offset.saturating_add(limit),
            ))
        });
        let prev = (offset > 0).then(|| {
            Link::new(&series_page_href(
                query,
                limit,
                offset.saturating_sub(limit),
            ))
        });
        Self {
            next,
            prev,
            search: Link::templated("/api/v1/library/series{?name,limit,offset}"),
            self_link: Link::new(&series_page_href(query, limit, offset)),
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(description = "The partial show representations embedded in a catalog page.")]
#[non_exhaustive]
pub(crate) struct SeriesEmbedded {
    pub items: Vec<SeriesSummaryResponse>,
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(description = "Shows matching the requested filters.")]
#[non_exhaustive]
pub(crate) struct SeriesListResponse {
    #[serde(rename = "_embedded")]
    pub embedded: SeriesEmbedded,
    #[serde(rename = "_links")]
    pub links: SeriesListLinks,
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(description = "An episode representation.")]
#[non_exhaustive]
pub(crate) struct EpisodeResponse {
    #[schema(format = "date")]
    pub air_date: Option<String>,
    pub id: u32,
    #[serde(rename = "_links")]
    pub links: SeriesEpisodeLinks,
    pub name: String,
    pub plot: String,
    pub season_index: u32,
    pub series_id: NumericID,
    pub video: VideoResponse,
}

impl From<&ListSeriesEpisodesItem> for EpisodeResponse {
    fn from(item: &ListSeriesEpisodesItem) -> Self {
        Self {
            air_date: item.air_date().map(format_date),
            id: item.id(),
            links: SeriesEpisodeLinks::for_episode(
                item.series_id(),
                item.season_index(),
                item.id(),
            ),
            name: item.name().to_owned(),
            plot: item.plot().to_owned(),
            season_index: item.season_index(),
            series_id: item.series_id(),
            video: VideoResponse::from(item.video()),
        }
    }
}

impl From<&GetSeriesEpisodeResponse> for EpisodeResponse {
    fn from(response: &GetSeriesEpisodeResponse) -> Self {
        Self {
            air_date: response.air_date().map(format_date),
            id: response.id(),
            links: SeriesEpisodeLinks::for_episode(
                response.series_id(),
                response.season_index(),
                response.id(),
            ),
            name: response.name().to_owned(),
            plot: response.plot().to_owned(),
            season_index: response.season_index(),
            series_id: response.series_id(),
            video: VideoResponse::from(response.video()),
        }
    }
}

impl EpisodeResponse {
    #[must_use]
    pub(crate) fn from_episode(series_id: NumericID, season_index: u32, episode: &Episode) -> Self {
        let episode_index = episode.index().value();
        Self {
            air_date: episode.air_date().map(format_date),
            id: episode_index,
            links: SeriesEpisodeLinks::for_episode(series_id, season_index, episode_index),
            name: episode.name().to_owned(),
            plot: episode.plot().to_owned(),
            season_index,
            series_id,
            video: VideoResponse::from(episode.video()),
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(description = "Episodes of one season.")]
#[non_exhaustive]
pub(crate) struct EpisodeListResponse {
    pub items: Vec<EpisodeResponse>,
    #[serde(rename = "_links")]
    pub links: SelfLinks,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
#[schema(
    description = "HAL links exposed by a music playlist representation.\n\nThe `self` link addresses the canonical playlist; the `tracks` link exposes\nthe alias route that serves the playlist with its embedded tracks. A cover\nis exposed as the `cover` link when the playlist stores artwork."
)]
#[non_exhaustive]
pub(crate) struct PlaylistLinks {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cover: Option<Link>,
    #[serde(rename = "self")]
    pub self_link: Link,
    pub tracks: Link,
}

impl PlaylistLinks {
    #[must_use]
    fn for_playlist(playlist_id: NumericID, cover_image_id: Option<NumericID>) -> Self {
        Self {
            cover: cover_image_id.map(|image_id| Link::new(&asset_image_href(image_id))),
            self_link: Link::new(&format!("/api/v1/library/music/playlist/{playlist_id}")),
            tracks: Link::new(&format!(
                "/api/v1/library/music/playlist/{playlist_id}/track"
            )),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
#[schema(
    description = "HAL links exposed by a playlist track representation.\n\nThe `self` link addresses the track and the `playlist` link the playlist that\nsequences it."
)]
#[non_exhaustive]
pub(crate) struct PlaylistTrackLinks {
    pub playlist: Link,
    #[serde(rename = "self")]
    pub self_link: Link,
}

impl PlaylistTrackLinks {
    #[must_use]
    fn for_track(playlist_id: NumericID, track_index: u32) -> Self {
        Self {
            playlist: Link::new(&format!("/api/v1/library/music/playlist/{playlist_id}")),
            self_link: Link::new(&format!(
                "/api/v1/library/music/playlist/{playlist_id}/track/{track_index}"
            )),
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(description = "One track of a music playlist.")]
#[non_exhaustive]
pub(crate) struct PlaylistTrackResponse {
    pub file_id: NumericID,
    pub id: u32,
    pub isrc_code: Option<String>,
    #[serde(rename = "_links")]
    pub links: PlaylistTrackLinks,
    pub name: Option<String>,
    pub recording_id: NumericID,
}

impl PlaylistTrackResponse {
    #[must_use]
    pub(crate) fn new(playlist_id: NumericID, track: &MusicRecording) -> Self {
        let index = track.index().playlist_index().unwrap_or_default();
        Self {
            file_id: track.file_id(),
            id: index,
            isrc_code: track.isrc_code().map(str::to_owned),
            links: PlaylistTrackLinks::for_track(playlist_id, index),
            name: track.name().map(str::to_owned),
            recording_id: track.id(),
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(description = "A music playlist representation.")]
#[non_exhaustive]
pub(crate) struct PlaylistResponse {
    pub cover_image_id: Option<NumericID>,
    #[schema(format = "date-time")]
    pub created_at: String,
    pub id: NumericID,
    pub is_public: bool,
    #[schema(format = "date-time")]
    pub last_modified_at: String,
    #[serde(rename = "_links")]
    pub links: PlaylistLinks,
    pub name: String,
    pub owner_id: NumericID,
    pub track_count: usize,
    pub tracks: Vec<PlaylistTrackResponse>,
}

impl PlaylistResponse {
    #[must_use]
    pub(crate) fn from_listed(item: &ListPlaylistsItem) -> Self {
        Self {
            cover_image_id: item.cover_image_id(),
            created_at: format_timestamp(item.created_at()),
            id: item.id(),
            is_public: item.is_public(),
            last_modified_at: format_timestamp(item.last_modified_at()),
            links: PlaylistLinks::for_playlist(item.id(), item.cover_image_id()),
            name: item.name().to_owned(),
            owner_id: item.user_id(),
            track_count: item.track_count(),
            tracks: Vec::new(),
        }
    }

    #[must_use]
    pub(crate) fn from_playlist(playlist: &MusicPlaylist) -> Self {
        Self {
            cover_image_id: playlist.cover_image_id(),
            created_at: format_timestamp(playlist.created_at()),
            id: playlist.id(),
            is_public: playlist.is_public(),
            last_modified_at: format_timestamp(playlist.last_modified_at()),
            links: PlaylistLinks::for_playlist(playlist.id(), playlist.cover_image_id()),
            name: playlist.name().to_owned(),
            owner_id: playlist.user_id(),
            track_count: playlist.tracks().len(),
            tracks: playlist
                .tracks()
                .iter()
                .map(|track| PlaylistTrackResponse::new(playlist.id(), track))
                .collect(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
#[schema(
    description = "HAL links exposed by a music playlist collection representation.\n\nThe `self` link addresses the collection view the representation is about,\n`next` and `prev` navigate that same view when another page exists, and the\ntemplated `search` link exposes the collection filters. The active filters\nand the page size are carried into every link so a filtered or paginated\nlisting stays navigable."
)]
#[non_exhaustive]
pub(crate) struct PlaylistListLinks {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next: Option<Link>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prev: Option<Link>,
    pub search: Link,
    #[serde(rename = "self")]
    pub self_link: Link,
}

impl PlaylistListLinks {
    #[must_use]
    pub(crate) fn for_page(
        query: &ListPlaylistsQuery,
        limit: usize,
        offset: usize,
        returned: usize,
        total: usize,
    ) -> Self {
        let next = (offset.saturating_add(returned) < total).then(|| {
            Link::new(&playlist_page_href(
                query,
                limit,
                offset.saturating_add(limit),
            ))
        });
        let prev = (offset > 0).then(|| {
            Link::new(&playlist_page_href(
                query,
                limit,
                offset.saturating_sub(limit),
            ))
        });
        Self {
            next,
            prev,
            search: Link::templated(
                "/api/v1/library/music/playlist{?name,is_public,owner_id,limit,offset}",
            ),
            self_link: Link::new(&playlist_page_href(query, limit, offset)),
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(description = "Playlists matching the requested filters.")]
#[non_exhaustive]
pub(crate) struct PlaylistListResponse {
    pub items: Vec<PlaylistResponse>,
    #[serde(rename = "_links")]
    pub links: PlaylistListLinks,
}

impl From<CreatePlaylistError> for ApiError {
    fn from(err: CreatePlaylistError) -> Self {
        match err {
            CreatePlaylistError::InvalidName | CreatePlaylistError::NameTooLong => {
                Self::UnprocessableEntity(err.to_string())
            }
            CreatePlaylistError::InvalidCover | CreatePlaylistError::NameAlreadyExists => {
                Self::Conflict(err.to_string())
            }
            CreatePlaylistError::Forbidden => Self::Forbidden(err.to_string()),
            CreatePlaylistError::NoSuchCaller => Self::Unauthorized(err.to_string()),
            CreatePlaylistError::Unknown(_) => Self::InternalServerError,
        }
    }
}

impl From<ListPlaylistsError> for ApiError {
    fn from(err: ListPlaylistsError) -> Self {
        match err {
            ListPlaylistsError::NoSuchCaller => Self::Unauthorized(err.to_string()),
            ListPlaylistsError::Unknown(_) => Self::InternalServerError,
        }
    }
}

impl From<GetPlaylistError> for ApiError {
    fn from(err: GetPlaylistError) -> Self {
        match err {
            GetPlaylistError::NoSuchPlaylist => Self::NotFound(err.to_string()),
            GetPlaylistError::NoSuchCaller => Self::Unauthorized(err.to_string()),
            GetPlaylistError::Unknown(_) => Self::InternalServerError,
        }
    }
}

impl From<GetPlaylistTrackError> for ApiError {
    fn from(err: GetPlaylistTrackError) -> Self {
        match err {
            GetPlaylistTrackError::NoSuchPlaylist | GetPlaylistTrackError::NoSuchTrack => {
                Self::NotFound(err.to_string())
            }
            GetPlaylistTrackError::NoSuchCaller => Self::Unauthorized(err.to_string()),
            GetPlaylistTrackError::Unknown(_) => Self::InternalServerError,
        }
    }
}

impl From<UpdatePlaylistError> for ApiError {
    fn from(err: UpdatePlaylistError) -> Self {
        match err {
            UpdatePlaylistError::InvalidCover
            | UpdatePlaylistError::NameAlreadyExists
            | UpdatePlaylistError::RecordingAlreadyPresent => Self::Conflict(err.to_string()),
            UpdatePlaylistError::Forbidden => Self::Forbidden(err.to_string()),
            UpdatePlaylistError::InvalidName
            | UpdatePlaylistError::NameTooLong
            | UpdatePlaylistError::NoSuchRecording => Self::UnprocessableEntity(err.to_string()),
            UpdatePlaylistError::NoSuchCaller => Self::Unauthorized(err.to_string()),
            UpdatePlaylistError::NoSuchPlaylist => Self::NotFound(err.to_string()),
            UpdatePlaylistError::Unknown(_) => Self::InternalServerError,
        }
    }
}

impl From<DeletePlaylistError> for ApiError {
    fn from(err: DeletePlaylistError) -> Self {
        match err {
            DeletePlaylistError::Forbidden => Self::Forbidden(err.to_string()),
            DeletePlaylistError::NoSuchCaller => Self::Unauthorized(err.to_string()),
            DeletePlaylistError::NoSuchPlaylist => Self::NotFound(err.to_string()),
            DeletePlaylistError::Unknown(_) => Self::InternalServerError,
        }
    }
}

impl From<RemovePlaylistTrackError> for ApiError {
    fn from(err: RemovePlaylistTrackError) -> Self {
        match err {
            RemovePlaylistTrackError::NoSuchPlaylist | RemovePlaylistTrackError::NoSuchTrack => {
                Self::NotFound(err.to_string())
            }
            RemovePlaylistTrackError::Forbidden => Self::Forbidden(err.to_string()),
            RemovePlaylistTrackError::NoSuchCaller => Self::Unauthorized(err.to_string()),
            RemovePlaylistTrackError::Unknown(_) => Self::InternalServerError,
        }
    }
}

impl From<ReorderPlaylistTracksError> for ApiError {
    fn from(err: ReorderPlaylistTracksError) -> Self {
        match err {
            ReorderPlaylistTracksError::Forbidden => Self::Forbidden(err.to_string()),
            ReorderPlaylistTracksError::InvalidOrder => Self::UnprocessableEntity(err.to_string()),
            ReorderPlaylistTracksError::NoSuchCaller => Self::Unauthorized(err.to_string()),
            ReorderPlaylistTracksError::NoSuchPlaylist => Self::NotFound(err.to_string()),
            ReorderPlaylistTracksError::Unknown(_) => Self::InternalServerError,
        }
    }
}

impl From<ListAlbumsError> for ApiError {
    fn from(err: ListAlbumsError) -> Self {
        match err {
            ListAlbumsError::NoSuchCaller => Self::Unauthorized(err.to_string()),
            ListAlbumsError::Unknown(_) => Self::InternalServerError,
        }
    }
}

impl From<GetAlbumError> for ApiError {
    fn from(err: GetAlbumError) -> Self {
        match err {
            GetAlbumError::NoSuchAlbum => Self::NotFound(err.to_string()),
            GetAlbumError::NoSuchCaller => Self::Unauthorized(err.to_string()),
            GetAlbumError::Unknown(_) => Self::InternalServerError,
        }
    }
}

impl From<CreateMusicAlbumError> for ApiError {
    fn from(err: CreateMusicAlbumError) -> Self {
        match err {
            CreateMusicAlbumError::Conflict => Self::Conflict(err.to_string()),
            CreateMusicAlbumError::Forbidden => Self::Forbidden(err.to_string()),
            CreateMusicAlbumError::InvalidGenre
            | CreateMusicAlbumError::InvalidName
            | CreateMusicAlbumError::NameTooLong
            | CreateMusicAlbumError::NoSuchGroup => Self::UnprocessableEntity(err.to_string()),
            CreateMusicAlbumError::NoSuchCaller => Self::Unauthorized(err.to_string()),
            CreateMusicAlbumError::Unknown(_) => Self::InternalServerError,
        }
    }
}

impl From<UpdateMusicAlbumError> for ApiError {
    fn from(err: UpdateMusicAlbumError) -> Self {
        match err {
            UpdateMusicAlbumError::Conflict => Self::Conflict(err.to_string()),
            UpdateMusicAlbumError::Forbidden => Self::Forbidden(err.to_string()),
            UpdateMusicAlbumError::InvalidGenre
            | UpdateMusicAlbumError::InvalidName
            | UpdateMusicAlbumError::NameTooLong
            | UpdateMusicAlbumError::NoSuchGroup => Self::UnprocessableEntity(err.to_string()),
            UpdateMusicAlbumError::NoSuchAlbum => Self::NotFound(err.to_string()),
            UpdateMusicAlbumError::NoSuchCaller => Self::Unauthorized(err.to_string()),
            UpdateMusicAlbumError::Unknown(_) => Self::InternalServerError,
        }
    }
}

impl From<PutAlbumMediumError> for ApiError {
    fn from(err: PutAlbumMediumError) -> Self {
        match err {
            PutAlbumMediumError::Conflict => Self::Conflict(err.to_string()),
            PutAlbumMediumError::DefaultAlbum | PutAlbumMediumError::InvalidMediumType => {
                Self::UnprocessableEntity(err.to_string())
            }
            PutAlbumMediumError::Forbidden => Self::Forbidden(err.to_string()),
            PutAlbumMediumError::NoSuchAlbum => Self::NotFound(err.to_string()),
            PutAlbumMediumError::NoSuchCaller => Self::Unauthorized(err.to_string()),
            PutAlbumMediumError::Unknown(_) => Self::InternalServerError,
        }
    }
}

impl From<PutAlbumTrackError> for ApiError {
    fn from(err: PutAlbumTrackError) -> Self {
        match err {
            PutAlbumTrackError::Conflict => Self::Conflict(err.to_string()),
            PutAlbumTrackError::DefaultAlbum | PutAlbumTrackError::NoSuchRecording => {
                Self::UnprocessableEntity(err.to_string())
            }
            PutAlbumTrackError::Forbidden => Self::Forbidden(err.to_string()),
            PutAlbumTrackError::NoSuchAlbum | PutAlbumTrackError::NoSuchMedium => {
                Self::NotFound(err.to_string())
            }
            PutAlbumTrackError::NoSuchCaller => Self::Unauthorized(err.to_string()),
            PutAlbumTrackError::Unknown(_) => Self::InternalServerError,
        }
    }
}

impl From<PatchAlbumTrackError> for ApiError {
    fn from(err: PatchAlbumTrackError) -> Self {
        match err {
            PatchAlbumTrackError::Conflict | PatchAlbumTrackError::IsrcAlreadyExists => {
                Self::Conflict(err.to_string())
            }
            PatchAlbumTrackError::DefaultAlbum
            | PatchAlbumTrackError::InvalidIsrc
            | PatchAlbumTrackError::InvalidName => Self::UnprocessableEntity(err.to_string()),
            PatchAlbumTrackError::Forbidden => Self::Forbidden(err.to_string()),
            PatchAlbumTrackError::NoSuchAlbum
            | PatchAlbumTrackError::NoSuchMedium
            | PatchAlbumTrackError::NoSuchTrack => Self::NotFound(err.to_string()),
            PatchAlbumTrackError::NoSuchCaller => Self::Unauthorized(err.to_string()),
            PatchAlbumTrackError::Unknown(_) => Self::InternalServerError,
        }
    }
}

impl From<ApplyMusicAlbumError> for ApiError {
    fn from(err: ApplyMusicAlbumError) -> Self {
        match err {
            ApplyMusicAlbumError::Conflict => Self::Conflict(err.to_string()),
            ApplyMusicAlbumError::DefaultAlbum
            | ApplyMusicAlbumError::InvalidPlacement
            | ApplyMusicAlbumError::InvalidReference
            | ApplyMusicAlbumError::UnknownProvider => Self::UnprocessableEntity(err.to_string()),
            ApplyMusicAlbumError::Forbidden => Self::Forbidden(err.to_string()),
            ApplyMusicAlbumError::NoSuchAlbum | ApplyMusicAlbumError::UnknownReference => {
                Self::NotFound(err.to_string())
            }
            ApplyMusicAlbumError::NoSuchCaller => Self::Unauthorized(err.to_string()),
            ApplyMusicAlbumError::ProviderUnavailable
            | ApplyMusicAlbumError::ProviderFailure
            | ApplyMusicAlbumError::Unknown(_) => Self::InternalServerError,
        }
    }
}

impl From<ApplyMovieError> for ApiError {
    fn from(err: ApplyMovieError) -> Self {
        match err {
            ApplyMovieError::Conflict => Self::Conflict(err.to_string()),
            ApplyMovieError::Forbidden => Self::Forbidden(err.to_string()),
            ApplyMovieError::InvalidReference => Self::UnprocessableEntity(err.to_string()),
            ApplyMovieError::NoSuchMovie | ApplyMovieError::UnknownReference => {
                Self::NotFound(err.to_string())
            }
            ApplyMovieError::NoSuchCaller => Self::Unauthorized(err.to_string()),
            ApplyMovieError::ProviderUnavailable
            | ApplyMovieError::ProviderFailure
            | ApplyMovieError::Unknown(_) => Self::InternalServerError,
        }
    }
}

impl From<ApplySeriesError> for ApiError {
    fn from(err: ApplySeriesError) -> Self {
        match err {
            ApplySeriesError::Conflict => Self::Conflict(err.to_string()),
            ApplySeriesError::Forbidden => Self::Forbidden(err.to_string()),
            ApplySeriesError::InvalidReference => Self::UnprocessableEntity(err.to_string()),
            ApplySeriesError::NoSuchSeries | ApplySeriesError::UnknownReference => {
                Self::NotFound(err.to_string())
            }
            ApplySeriesError::NoSuchCaller => Self::Unauthorized(err.to_string()),
            ApplySeriesError::ProviderUnavailable
            | ApplySeriesError::ProviderFailure
            | ApplySeriesError::Unknown(_) => Self::InternalServerError,
        }
    }
}

impl From<ApplySeriesEpisodeError> for ApiError {
    fn from(err: ApplySeriesEpisodeError) -> Self {
        match err {
            ApplySeriesEpisodeError::Conflict => Self::Conflict(err.to_string()),
            ApplySeriesEpisodeError::Forbidden => Self::Forbidden(err.to_string()),
            ApplySeriesEpisodeError::InvalidReference
            | ApplySeriesEpisodeError::PositionMismatch => {
                Self::UnprocessableEntity(err.to_string())
            }
            ApplySeriesEpisodeError::NoSuchEpisode
            | ApplySeriesEpisodeError::NoSuchSeason
            | ApplySeriesEpisodeError::NoSuchSeries
            | ApplySeriesEpisodeError::UnknownReference => Self::NotFound(err.to_string()),
            ApplySeriesEpisodeError::NoSuchCaller => Self::Unauthorized(err.to_string()),
            ApplySeriesEpisodeError::ProviderUnavailable
            | ApplySeriesEpisodeError::ProviderFailure
            | ApplySeriesEpisodeError::Unknown(_) => Self::InternalServerError,
        }
    }
}

impl From<CreateMusicGroupError> for ApiError {
    fn from(err: CreateMusicGroupError) -> Self {
        match err {
            CreateMusicGroupError::Forbidden => Self::Forbidden(err.to_string()),
            CreateMusicGroupError::InvalidCover | CreateMusicGroupError::NameAlreadyExists => {
                Self::Conflict(err.to_string())
            }
            CreateMusicGroupError::InvalidName | CreateMusicGroupError::NameTooLong => {
                Self::UnprocessableEntity(err.to_string())
            }
            CreateMusicGroupError::NoSuchCaller => Self::Unauthorized(err.to_string()),
            CreateMusicGroupError::Unknown(_) => Self::InternalServerError,
        }
    }
}

impl From<GetMusicGroupError> for ApiError {
    fn from(err: GetMusicGroupError) -> Self {
        match err {
            GetMusicGroupError::NoSuchGroup => Self::NotFound(err.to_string()),
            GetMusicGroupError::NoSuchCaller => Self::Unauthorized(err.to_string()),
            GetMusicGroupError::Unknown(_) => Self::InternalServerError,
        }
    }
}

impl From<ListMusicGroupsError> for ApiError {
    fn from(err: ListMusicGroupsError) -> Self {
        match err {
            ListMusicGroupsError::NoSuchCaller => Self::Unauthorized(err.to_string()),
            ListMusicGroupsError::Unknown(_) => Self::InternalServerError,
        }
    }
}

impl From<UpdateMusicGroupError> for ApiError {
    fn from(err: UpdateMusicGroupError) -> Self {
        match err {
            UpdateMusicGroupError::Conflict
            | UpdateMusicGroupError::InvalidCover
            | UpdateMusicGroupError::NameAlreadyExists => Self::Conflict(err.to_string()),
            UpdateMusicGroupError::Forbidden => Self::Forbidden(err.to_string()),
            UpdateMusicGroupError::InvalidName | UpdateMusicGroupError::NameTooLong => {
                Self::UnprocessableEntity(err.to_string())
            }
            UpdateMusicGroupError::NoSuchCaller => Self::Unauthorized(err.to_string()),
            UpdateMusicGroupError::NoSuchGroup => Self::NotFound(err.to_string()),
            UpdateMusicGroupError::Unknown(_) => Self::InternalServerError,
        }
    }
}

impl From<GetAlbumMediumError> for ApiError {
    fn from(err: GetAlbumMediumError) -> Self {
        match err {
            GetAlbumMediumError::NoSuchAlbum | GetAlbumMediumError::NoSuchMedium => {
                Self::NotFound(err.to_string())
            }
            GetAlbumMediumError::NoSuchCaller => Self::Unauthorized(err.to_string()),
            GetAlbumMediumError::Unknown(_) => Self::InternalServerError,
        }
    }
}

impl From<ListAlbumTracksError> for ApiError {
    fn from(err: ListAlbumTracksError) -> Self {
        match err {
            ListAlbumTracksError::NoSuchAlbum | ListAlbumTracksError::NoSuchMedium => {
                Self::NotFound(err.to_string())
            }
            ListAlbumTracksError::NoSuchCaller => Self::Unauthorized(err.to_string()),
            ListAlbumTracksError::Unknown(_) => Self::InternalServerError,
        }
    }
}

impl From<GetAlbumTrackError> for ApiError {
    fn from(err: GetAlbumTrackError) -> Self {
        match err {
            GetAlbumTrackError::NoSuchAlbum
            | GetAlbumTrackError::NoSuchMedium
            | GetAlbumTrackError::NoSuchTrack => Self::NotFound(err.to_string()),
            GetAlbumTrackError::NoSuchCaller => Self::Unauthorized(err.to_string()),
            GetAlbumTrackError::Unknown(_) => Self::InternalServerError,
        }
    }
}

impl From<IdentifyMusicError> for ApiError {
    fn from(err: IdentifyMusicError) -> Self {
        match err {
            IdentifyMusicError::NoSuchCaller => Self::Unauthorized(err.to_string()),
            IdentifyMusicError::NotPermitted => Self::NotFound(err.to_string()),
            IdentifyMusicError::Unavailable | IdentifyMusicError::Unknown(_) => {
                Self::InternalServerError
            }
        }
    }
}

impl From<ResolveMusicMetadataError> for ApiError {
    fn from(err: ResolveMusicMetadataError) -> Self {
        match err {
            ResolveMusicMetadataError::NoSuchCaller => Self::Unauthorized(err.to_string()),
            ResolveMusicMetadataError::NotPermitted
            | ResolveMusicMetadataError::UnknownProvider => Self::NotFound(err.to_string()),
            ResolveMusicMetadataError::Unavailable | ResolveMusicMetadataError::Unknown(_) => {
                Self::InternalServerError
            }
        }
    }
}

impl From<IdentifyVideoError> for ApiError {
    fn from(err: IdentifyVideoError) -> Self {
        match err {
            IdentifyVideoError::NoSuchCaller => Self::Unauthorized(err.to_string()),
            IdentifyVideoError::NotPermitted => Self::NotFound(err.to_string()),
            IdentifyVideoError::Unavailable | IdentifyVideoError::Unknown(_) => {
                Self::InternalServerError
            }
        }
    }
}

impl From<ResolveVideoMetadataError> for ApiError {
    fn from(err: ResolveVideoMetadataError) -> Self {
        match err {
            ResolveVideoMetadataError::NoSuchCaller => Self::Unauthorized(err.to_string()),
            ResolveVideoMetadataError::NotPermitted => Self::NotFound(err.to_string()),
            ResolveVideoMetadataError::KindMismatch
            | ResolveVideoMetadataError::PositionMismatch => {
                Self::UnprocessableEntity(err.to_string())
            }
            ResolveVideoMetadataError::Unavailable | ResolveVideoMetadataError::Unknown(_) => {
                Self::InternalServerError
            }
        }
    }
}

impl From<ListMoviesError> for ApiError {
    fn from(err: ListMoviesError) -> Self {
        match err {
            ListMoviesError::NoSuchCaller => Self::Unauthorized(err.to_string()),
            ListMoviesError::Unknown(_) => Self::InternalServerError,
        }
    }
}

impl From<GetMovieError> for ApiError {
    fn from(err: GetMovieError) -> Self {
        match err {
            GetMovieError::NoSuchMovie => Self::NotFound(err.to_string()),
            GetMovieError::NoSuchCaller => Self::Unauthorized(err.to_string()),
            GetMovieError::Unknown(_) => Self::InternalServerError,
        }
    }
}

impl From<ListSeriesError> for ApiError {
    fn from(err: ListSeriesError) -> Self {
        match err {
            ListSeriesError::NoSuchCaller => Self::Unauthorized(err.to_string()),
            ListSeriesError::Unknown(_) => Self::InternalServerError,
        }
    }
}

impl From<GetSeriesError> for ApiError {
    fn from(err: GetSeriesError) -> Self {
        match err {
            GetSeriesError::NoSuchSeries => Self::NotFound(err.to_string()),
            GetSeriesError::NoSuchCaller => Self::Unauthorized(err.to_string()),
            GetSeriesError::Unknown(_) => Self::InternalServerError,
        }
    }
}

impl From<GetSeriesSeasonError> for ApiError {
    fn from(err: GetSeriesSeasonError) -> Self {
        match err {
            GetSeriesSeasonError::NoSuchSeries | GetSeriesSeasonError::NoSuchSeason => {
                Self::NotFound(err.to_string())
            }
            GetSeriesSeasonError::NoSuchCaller => Self::Unauthorized(err.to_string()),
            GetSeriesSeasonError::Unknown(_) => Self::InternalServerError,
        }
    }
}

impl From<ListSeriesEpisodesError> for ApiError {
    fn from(err: ListSeriesEpisodesError) -> Self {
        match err {
            ListSeriesEpisodesError::NoSuchSeries | ListSeriesEpisodesError::NoSuchSeason => {
                Self::NotFound(err.to_string())
            }
            ListSeriesEpisodesError::NoSuchCaller => Self::Unauthorized(err.to_string()),
            ListSeriesEpisodesError::Unknown(_) => Self::InternalServerError,
        }
    }
}

impl From<GetSeriesEpisodeError> for ApiError {
    fn from(err: GetSeriesEpisodeError) -> Self {
        match err {
            GetSeriesEpisodeError::NoSuchSeries
            | GetSeriesEpisodeError::NoSuchSeason
            | GetSeriesEpisodeError::NoSuchEpisode => Self::NotFound(err.to_string()),
            GetSeriesEpisodeError::NoSuchCaller => Self::Unauthorized(err.to_string()),
            GetSeriesEpisodeError::Unknown(_) => Self::InternalServerError,
        }
    }
}

impl From<CreateMovieError> for ApiError {
    fn from(err: CreateMovieError) -> Self {
        match err {
            CreateMovieError::Conflict => Self::Conflict(err.to_string()),
            CreateMovieError::Forbidden => Self::Forbidden(err.to_string()),
            CreateMovieError::InvalidCountry
            | CreateMovieError::InvalidGenre
            | CreateMovieError::InvalidName
            | CreateMovieError::NameTooLong
            | CreateMovieError::NoSuchVideo => Self::UnprocessableEntity(err.to_string()),
            CreateMovieError::NoSuchCaller => Self::Unauthorized(err.to_string()),
            CreateMovieError::Unknown(_) => Self::InternalServerError,
        }
    }
}

impl From<UpdateMovieError> for ApiError {
    fn from(err: UpdateMovieError) -> Self {
        match err {
            UpdateMovieError::Conflict => Self::Conflict(err.to_string()),
            UpdateMovieError::Forbidden => Self::Forbidden(err.to_string()),
            UpdateMovieError::InvalidCountry
            | UpdateMovieError::InvalidGenre
            | UpdateMovieError::InvalidName
            | UpdateMovieError::NameTooLong => Self::UnprocessableEntity(err.to_string()),
            UpdateMovieError::NoSuchMovie => Self::NotFound(err.to_string()),
            UpdateMovieError::NoSuchCaller => Self::Unauthorized(err.to_string()),
            UpdateMovieError::Unknown(_) => Self::InternalServerError,
        }
    }
}

impl From<CreateSeriesError> for ApiError {
    fn from(err: CreateSeriesError) -> Self {
        match err {
            CreateSeriesError::Conflict => Self::Conflict(err.to_string()),
            CreateSeriesError::Forbidden => Self::Forbidden(err.to_string()),
            CreateSeriesError::InvalidCountry
            | CreateSeriesError::InvalidGenre
            | CreateSeriesError::InvalidName
            | CreateSeriesError::NameTooLong => Self::UnprocessableEntity(err.to_string()),
            CreateSeriesError::NoSuchCaller => Self::Unauthorized(err.to_string()),
            CreateSeriesError::Unknown(_) => Self::InternalServerError,
        }
    }
}

impl From<UpdateSeriesError> for ApiError {
    fn from(err: UpdateSeriesError) -> Self {
        match err {
            UpdateSeriesError::Conflict => Self::Conflict(err.to_string()),
            UpdateSeriesError::Forbidden => Self::Forbidden(err.to_string()),
            UpdateSeriesError::InvalidCountry
            | UpdateSeriesError::InvalidGenre
            | UpdateSeriesError::InvalidName
            | UpdateSeriesError::NameTooLong => Self::UnprocessableEntity(err.to_string()),
            UpdateSeriesError::NoSuchSeries => Self::NotFound(err.to_string()),
            UpdateSeriesError::NoSuchCaller => Self::Unauthorized(err.to_string()),
            UpdateSeriesError::Unknown(_) => Self::InternalServerError,
        }
    }
}

impl From<PutSeriesSeasonError> for ApiError {
    fn from(err: PutSeriesSeasonError) -> Self {
        match err {
            PutSeriesSeasonError::Conflict => Self::Conflict(err.to_string()),
            PutSeriesSeasonError::Forbidden => Self::Forbidden(err.to_string()),
            PutSeriesSeasonError::NoSuchSeries => Self::NotFound(err.to_string()),
            PutSeriesSeasonError::NoSuchCaller => Self::Unauthorized(err.to_string()),
            PutSeriesSeasonError::Unknown(_) => Self::InternalServerError,
        }
    }
}

impl From<UpdateSeriesSeasonError> for ApiError {
    fn from(err: UpdateSeriesSeasonError) -> Self {
        match err {
            UpdateSeriesSeasonError::Conflict => Self::Conflict(err.to_string()),
            UpdateSeriesSeasonError::Forbidden => Self::Forbidden(err.to_string()),
            UpdateSeriesSeasonError::NoSuchSeason | UpdateSeriesSeasonError::NoSuchSeries => {
                Self::NotFound(err.to_string())
            }
            UpdateSeriesSeasonError::NoSuchCaller => Self::Unauthorized(err.to_string()),
            UpdateSeriesSeasonError::Unknown(_) => Self::InternalServerError,
        }
    }
}

impl From<PutSeriesEpisodeError> for ApiError {
    fn from(err: PutSeriesEpisodeError) -> Self {
        match err {
            PutSeriesEpisodeError::Conflict => Self::Conflict(err.to_string()),
            PutSeriesEpisodeError::Forbidden => Self::Forbidden(err.to_string()),
            PutSeriesEpisodeError::InvalidName
            | PutSeriesEpisodeError::NameTooLong
            | PutSeriesEpisodeError::NoSuchVideo => Self::UnprocessableEntity(err.to_string()),
            PutSeriesEpisodeError::NoSuchSeason | PutSeriesEpisodeError::NoSuchSeries => {
                Self::NotFound(err.to_string())
            }
            PutSeriesEpisodeError::NoSuchCaller => Self::Unauthorized(err.to_string()),
            PutSeriesEpisodeError::Unknown(_) => Self::InternalServerError,
        }
    }
}

impl From<UpdateSeriesEpisodeError> for ApiError {
    fn from(err: UpdateSeriesEpisodeError) -> Self {
        match err {
            UpdateSeriesEpisodeError::Forbidden => Self::Forbidden(err.to_string()),
            UpdateSeriesEpisodeError::InvalidName | UpdateSeriesEpisodeError::NameTooLong => {
                Self::UnprocessableEntity(err.to_string())
            }
            UpdateSeriesEpisodeError::NoSuchEpisode
            | UpdateSeriesEpisodeError::NoSuchSeason
            | UpdateSeriesEpisodeError::NoSuchSeries => Self::NotFound(err.to_string()),
            UpdateSeriesEpisodeError::NoSuchCaller => Self::Unauthorized(err.to_string()),
            UpdateSeriesEpisodeError::Unknown(_) => Self::InternalServerError,
        }
    }
}

#[must_use]
fn gallery_item_self_href(gallery_id: NumericID, item_id: NumericID) -> String {
    format!("/api/v1/library/gallery/{gallery_id}/item/{item_id}")
}

pub(crate) fn parse_gallery_id(value: &str) -> Result<NumericID, ApiError> {
    value.parse::<NumericID>().map_err(|_| {
        warn!(
            target: "security",
            event = "input_validation_failed",
            field = "gallery_id",
            reason = "invalid_identifier",
            "rejected a malformed gallery identifier"
        );
        ApiError::BadRequest("invalid gallery identifier".to_owned())
    })
}

pub(crate) fn parse_item_id(value: &str) -> Result<NumericID, ApiError> {
    value.parse::<NumericID>().map_err(|_| {
        warn!(
            target: "security",
            event = "input_validation_failed",
            field = "item_id",
            reason = "invalid_identifier",
            "rejected a malformed item identifier"
        );
        ApiError::BadRequest("invalid item identifier".to_owned())
    })
}

fn playlist_page_href(query: &ListPlaylistsQuery, limit: usize, offset: usize) -> String {
    let mut href = String::from("/api/v1/library/music/playlist?");
    if let Some(name) = query.name.as_deref() {
        href.push_str("name=");
        for byte in name.bytes() {
            match byte {
                b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                    href.push(char::from(byte));
                }
                _ => {
                    let high = char::from_digit(u32::from(byte >> 4u8), 16)
                        .unwrap_or('0')
                        .to_ascii_uppercase();
                    let low = char::from_digit(u32::from(byte & 0x0fu8), 16)
                        .unwrap_or('0')
                        .to_ascii_uppercase();
                    href.push('%');
                    href.push(high);
                    href.push(low);
                }
            }
        }
        href.push('&');
    }
    if let Some(is_public) = query.is_public {
        href.push_str("is_public=");
        href.push_str(if is_public { "true" } else { "false" });
        href.push('&');
    }
    if let Some(owner_id) = query.owner_id {
        href.push_str("owner_id=");
        href.push_str(&owner_id.to_string());
        href.push('&');
    }
    href.push_str("limit=");
    href.push_str(&limit.to_string());
    href.push_str("&offset=");
    href.push_str(&offset.to_string());
    href
}

fn album_page_href(query: &ListAlbumsQuery, limit: usize, offset: usize) -> String {
    let mut href = String::from("/api/v1/library/music/album?");
    if let Some(name) = query.name.as_deref() {
        href.push_str("name=");
        for byte in name.bytes() {
            match byte {
                b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                    href.push(char::from(byte));
                }
                _ => {
                    let high = char::from_digit(u32::from(byte >> 4u8), 16)
                        .unwrap_or('0')
                        .to_ascii_uppercase();
                    let low = char::from_digit(u32::from(byte & 0x0fu8), 16)
                        .unwrap_or('0')
                        .to_ascii_uppercase();
                    href.push('%');
                    href.push(high);
                    href.push(low);
                }
            }
        }
        href.push('&');
    }
    href.push_str("limit=");
    href.push_str(&limit.to_string());
    href.push_str("&offset=");
    href.push_str(&offset.to_string());
    href
}

fn group_page_href(query: &ListMusicGroupsQuery, limit: usize, offset: usize) -> String {
    let mut href = String::from("/api/v1/library/music/group?");
    push_name_filter(&mut href, query.name.as_deref());
    href.push_str("limit=");
    href.push_str(&limit.to_string());
    href.push_str("&offset=");
    href.push_str(&offset.to_string());
    href
}

fn movie_page_href(query: &ListMoviesQuery, limit: usize, offset: usize) -> String {
    let mut href = String::from("/api/v1/library/movie?");
    push_name_filter(&mut href, query.name.as_deref());
    href.push_str("limit=");
    href.push_str(&limit.to_string());
    href.push_str("&offset=");
    href.push_str(&offset.to_string());
    href
}

fn series_page_href(query: &ListSeriesQuery, limit: usize, offset: usize) -> String {
    let mut href = String::from("/api/v1/library/series?");
    push_name_filter(&mut href, query.name.as_deref());
    href.push_str("limit=");
    href.push_str(&limit.to_string());
    href.push_str("&offset=");
    href.push_str(&offset.to_string());
    href
}

fn push_name_filter(href: &mut String, name: Option<&str>) {
    let Some(filter) = name else {
        return;
    };
    href.push_str("name=");
    for byte in filter.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                href.push(char::from(byte));
            }
            _ => {
                let high = char::from_digit(u32::from(byte >> 4u8), 16)
                    .unwrap_or('0')
                    .to_ascii_uppercase();
                let low = char::from_digit(u32::from(byte & 0x0fu8), 16)
                    .unwrap_or('0')
                    .to_ascii_uppercase();
                href.push('%');
                href.push(high);
                href.push(low);
            }
        }
    }
    href.push('&');
}

pub(crate) fn parse_album_id(value: &str) -> Result<NumericID, ApiError> {
    value.parse::<NumericID>().map_err(|_| {
        warn!(
            target: "security",
            event = "input_validation_failed",
            field = "album_id",
            reason = "invalid_identifier",
            "rejected a malformed music album identifier"
        );
        ApiError::BadRequest("invalid music album identifier".to_owned())
    })
}

pub(crate) fn parse_group_id(value: &str) -> Result<NumericID, ApiError> {
    value.parse::<NumericID>().map_err(|_| {
        warn!(
            target: "security",
            event = "input_validation_failed",
            field = "group_id",
            reason = "invalid_identifier",
            "rejected a malformed music group identifier"
        );
        ApiError::BadRequest("invalid music group identifier".to_owned())
    })
}

pub(crate) fn parse_season_index(value: &str) -> Result<u32, ApiError> {
    let parsed = value.parse::<u64>().map_err(|_| {
        warn!(
            target: "security",
            event = "input_validation_failed",
            field = "season_index",
            reason = "invalid_index",
            "rejected a malformed season index"
        );
        ApiError::BadRequest("invalid season index".to_owned())
    })?;
    u32::try_from(parsed).map_err(|_| {
        warn!(
            target: "security",
            event = "input_validation_failed",
            field = "season_index",
            reason = "index_out_of_range",
            "rejected an out-of-range season index"
        );
        ApiError::UnprocessableEntity("invalid season index".to_owned())
    })
}

pub(crate) fn parse_episode_index(value: &str) -> Result<u32, ApiError> {
    let parsed = value.parse::<u64>().map_err(|_| {
        warn!(
            target: "security",
            event = "input_validation_failed",
            field = "episode_index",
            reason = "invalid_index",
            "rejected a malformed episode index"
        );
        ApiError::BadRequest("invalid episode index".to_owned())
    })?;
    u32::try_from(parsed).map_err(|_| {
        warn!(
            target: "security",
            event = "input_validation_failed",
            field = "episode_index",
            reason = "index_out_of_range",
            "rejected an out-of-range episode index"
        );
        ApiError::UnprocessableEntity("invalid episode index".to_owned())
    })
}

pub(crate) fn parse_series_id(value: &str) -> Result<NumericID, ApiError> {
    value.parse::<NumericID>().map_err(|_| {
        warn!(
            target: "security",
            event = "input_validation_failed",
            field = "series_id",
            reason = "invalid_identifier",
            "rejected a malformed show identifier"
        );
        ApiError::BadRequest("invalid show identifier".to_owned())
    })
}

pub(crate) fn parse_index(
    value: &str,
    field: &'static str,
    message: &'static str,
) -> Result<u8, ApiError> {
    let parsed = value.parse::<u64>().map_err(|_| {
        warn!(
            target: "security",
            event = "input_validation_failed",
            field = field,
            reason = "invalid_index",
            "rejected a malformed music index"
        );
        ApiError::BadRequest(message.to_owned())
    })?;
    u8::try_from(parsed).map_err(|_| {
        warn!(
            target: "security",
            event = "input_validation_failed",
            field = field,
            reason = "index_out_of_range",
            "rejected an out-of-range music index"
        );
        ApiError::UnprocessableEntity(message.to_owned())
    })
}

pub(crate) fn parse_write_index(
    value: &str,
    field: &'static str,
    message: &'static str,
) -> Result<u8, ApiError> {
    parse_index(value, field, message)
}

pub(crate) fn deserialize_field_update<'de, D, T>(
    deserializer: D,
) -> Result<FieldUpdate<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: serde::Deserialize<'de>,
{
    Option::<T>::deserialize(deserializer)
        .map(|value| value.map_or(FieldUpdate::Clear, FieldUpdate::Set))
}

pub(crate) fn parse_playlist_id(value: &str) -> Result<NumericID, ApiError> {
    value.parse::<NumericID>().map_err(|_| {
        warn!(
            target: "security",
            event = "input_validation_failed",
            field = "playlist_id",
            reason = "invalid_identifier",
            "rejected a malformed music playlist identifier"
        );
        ApiError::BadRequest("invalid music playlist identifier".to_owned())
    })
}

pub(crate) fn parse_playlist_track_index(value: &str) -> Result<u32, ApiError> {
    let parsed = value.parse::<u64>().map_err(|_| {
        warn!(
            target: "security",
            event = "input_validation_failed",
            field = "track_index",
            reason = "invalid_index",
            "rejected a malformed playlist track index"
        );
        ApiError::BadRequest("invalid playlist track index".to_owned())
    })?;
    u32::try_from(parsed).map_err(|_| {
        warn!(
            target: "security",
            event = "input_validation_failed",
            field = "track_index",
            reason = "index_out_of_range",
            "rejected an out-of-range playlist track index"
        );
        ApiError::UnprocessableEntity("invalid playlist track index".to_owned())
    })
}

pub(crate) fn encode_path_segment(value: &str) -> String {
    use std::fmt::Write as _;
    let mut encoded = String::with_capacity(value.len());
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric()
            || matches!(
                byte,
                b'-' | b'.'
                    | b'_'
                    | b'~'
                    | b'!'
                    | b'$'
                    | b'&'
                    | b'\''
                    | b'('
                    | b')'
                    | b'*'
                    | b'+'
                    | b','
                    | b';'
                    | b'='
                    | b':'
                    | b'@'
            )
        {
            encoded.push(char::from(byte));
        } else {
            let _ignored = write!(encoded, "%{byte:02X}");
        }
    }
    encoded
}

pub(crate) fn parse_wire_date(value: &str) -> Result<NaiveDate, ()> {
    if value.len() != 10 {
        return Err(());
    }
    let bytes = value.as_bytes();
    for (index, byte) in bytes.iter().enumerate() {
        let valid = if matches!(index, 4 | 7) {
            *byte == b'-'
        } else {
            byte.is_ascii_digit()
        };
        if !valid {
            return Err(());
        }
    }
    NaiveDate::parse_from_str(value, DATE_FORMAT).map_err(|_error| ())
}

fn format_date(value: NaiveDate) -> String {
    value.format(DATE_FORMAT).to_string()
}

fn format_timestamp(value: NaiveDateTime) -> String {
    value.format(TIMESTAMP_FORMAT).to_string()
}

pub(crate) fn library_router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(
            get_album_list::get_album_list,
            post_album::post_album
        ))
        .routes(routes!(get_album::get_album, patch_album::patch_album))
        .routes(routes!(
            get_album_medium::get_album_medium,
            put_album_medium::put_album_medium
        ))
        .routes(routes!(get_album_track_list::get_album_track_list))
        .routes(routes!(
            get_album_track::get_album_track,
            put_album_track::put_album_track,
            patch_album_track::patch_album_track
        ))
        .routes(routes!(post_album_apply::post_album_apply))
        .routes(routes!(
            get_music_group_list::get_music_group_list,
            post_music_group::post_music_group
        ))
        .routes(routes!(
            get_music_group::get_music_group,
            patch_music_group::patch_music_group
        ))
        .routes(routes!(
            get_gallery_list::get_gallery_list,
            post_gallery::post_gallery
        ))
        .routes(routes!(
            get_gallery::get_gallery,
            delete_gallery::delete_gallery
        ))
        .routes(routes!(
            get_gallery_item_list::get_gallery_item_list,
            post_gallery_item::post_gallery_item
        ))
        .routes(routes!(
            get_gallery_item::get_gallery_item,
            delete_gallery_item::delete_gallery_item
        ))
        .routes(routes!(
            get_movie_list::get_movie_list,
            post_movie::post_movie
        ))
        .routes(routes!(get_movie::get_movie, patch_movie::patch_movie))
        .routes(routes!(post_movie_apply::post_movie_apply))
        .routes(routes!(get_movie_identify::get_movie_identify))
        .routes(routes!(
            get_movie_identify_metadata::get_movie_identify_metadata
        ))
        .routes(routes!(get_music_identify::get_music_identify))
        .routes(routes!(
            get_music_identify_metadata::get_music_identify_metadata
        ))
        .routes(routes!(
            get_series_list::get_series_list,
            post_series::post_series
        ))
        .routes(routes!(get_series::get_series, patch_series::patch_series))
        .routes(routes!(post_series_apply::post_series_apply))
        .routes(routes!(get_series_identify::get_series_identify))
        .routes(routes!(
            get_series_identify_metadata::get_series_identify_metadata
        ))
        .routes(routes!(
            get_series_season::get_series_season,
            put_series_season::put_series_season,
            patch_series_season::patch_series_season
        ))
        .routes(routes!(get_series_episode_list::get_series_episode_list))
        .routes(routes!(
            get_series_episode::get_series_episode,
            put_series_episode::put_series_episode,
            patch_series_episode::patch_series_episode
        ))
        .routes(routes!(
            post_series_episode_apply::post_series_episode_apply
        ))
        .routes(routes!(
            get_playlist_list::get_playlist_list,
            post_playlist::post_playlist
        ))
        .routes(routes!(
            get_playlist::get_playlist,
            patch_playlist::patch_playlist,
            delete_playlist::delete_playlist
        ))
        .routes(routes!(
            get_playlist_track_list::get_playlist_track_list,
            put_playlist_track::put_playlist_track
        ))
        .routes(routes!(
            get_playlist_track::get_playlist_track,
            delete_playlist_track::delete_playlist_track
        ))
}

pub(crate) fn library_routes(state: &AppState) -> OpenApiRouter<()> {
    library_router()
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            authenticate::<JwtTokenProvider>,
        ))
        .with_state(state.clone())
}
