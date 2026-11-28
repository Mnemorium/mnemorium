//! The `Resource` model.

use super::grant::Grant;
use crate::domain::NumericID;

pub(crate) const MAX_AUTHORIZATION_DEPTH: usize = 32;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub(crate) enum ResourceKind {
    Audio,
    Catalogue,
    Episode,
    File,
    Gallery,
    GalleryCollection,
    GalleryItem,
    Image,
    Instance,
    Library,
    Movie,
    MusicAlbum,
    MusicGroup,
    MusicMedium,
    MusicPlaylist,
    MusicRecording,
    PlaylistCollection,
    Season,
    Series,
    Upload,
    UploadCollection,
    User,
    UserCollection,
    Video,
}

impl ResourceKind {
    #[must_use]
    pub(crate) fn as_wire(self) -> &'static str {
        match self {
            Self::Audio => "AUDIO",
            Self::Catalogue => "CATALOGUE",
            Self::Episode => "EPISODE",
            Self::File => "FILE",
            Self::Gallery => "GALLERY",
            Self::GalleryCollection => "GALLERY_COLLECTION",
            Self::GalleryItem => "GALLERY_ITEM",
            Self::Image => "IMAGE",
            Self::Instance => "INSTANCE",
            Self::Library => "LIBRARY",
            Self::Movie => "MOVIE",
            Self::MusicAlbum => "MUSIC_ALBUM",
            Self::MusicGroup => "MUSIC_GROUP",
            Self::MusicMedium => "MUSIC_MEDIUM",
            Self::MusicPlaylist => "MUSIC_PLAYLIST",
            Self::MusicRecording => "MUSIC_RECORDING",
            Self::PlaylistCollection => "PLAYLIST_COLLECTION",
            Self::Season => "SEASON",
            Self::Series => "SERIES",
            Self::Upload => "UPLOAD",
            Self::UploadCollection => "UPLOAD_COLLECTION",
            Self::User => "USER",
            Self::UserCollection => "USER_COLLECTION",
            Self::Video => "VIDEO",
        }
    }

    #[must_use]
    pub(crate) fn from_wire(value: &str) -> Option<Self> {
        Some(match value {
            "AUDIO" => Self::Audio,
            "CATALOGUE" => Self::Catalogue,
            "EPISODE" => Self::Episode,
            "FILE" => Self::File,
            "GALLERY" => Self::Gallery,
            "GALLERY_COLLECTION" => Self::GalleryCollection,
            "GALLERY_ITEM" => Self::GalleryItem,
            "IMAGE" => Self::Image,
            "INSTANCE" => Self::Instance,
            "LIBRARY" => Self::Library,
            "MOVIE" => Self::Movie,
            "MUSIC_ALBUM" => Self::MusicAlbum,
            "MUSIC_GROUP" => Self::MusicGroup,
            "MUSIC_MEDIUM" => Self::MusicMedium,
            "MUSIC_PLAYLIST" => Self::MusicPlaylist,
            "MUSIC_RECORDING" => Self::MusicRecording,
            "PLAYLIST_COLLECTION" => Self::PlaylistCollection,
            "SEASON" => Self::Season,
            "SERIES" => Self::Series,
            "UPLOAD" => Self::Upload,
            "UPLOAD_COLLECTION" => Self::UploadCollection,
            "USER" => Self::User,
            "USER_COLLECTION" => Self::UserCollection,
            "VIDEO" => Self::Video,
            _ => return None,
        })
    }

    #[must_use]
    pub(crate) fn is_asset(self) -> bool {
        matches!(self, Self::Image | Self::Video | Self::Audio | Self::File)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub(crate) enum Visibility {
    Private,
    Public,
    Restricted,
}

impl Visibility {
    #[must_use]
    pub(crate) fn as_wire(self) -> &'static str {
        match self {
            Self::Private => "PRIVATE",
            Self::Restricted => "RESTRICTED",
            Self::Public => "PUBLIC",
        }
    }

    #[must_use]
    pub(crate) fn from_wire(value: &str) -> Option<Self> {
        match value {
            "PRIVATE" => Some(Self::Private),
            "RESTRICTED" => Some(Self::Restricted),
            "PUBLIC" => Some(Self::Public),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub(crate) enum ResourceRelationKind {
    AlbumMember,
    GroupMember,
    PlaylistEntry,
}

impl ResourceRelationKind {
    #[must_use]
    pub(crate) fn from_wire(value: &str) -> Option<Self> {
        match value {
            "ALBUM_MEMBER" => Some(Self::AlbumMember),
            "PLAYLIST_ENTRY" => Some(Self::PlaylistEntry),
            "GROUP_MEMBER" => Some(Self::GroupMember),
            _ => None,
        }
    }

    #[must_use]
    pub(crate) fn is_containment(self) -> bool {
        matches!(self, Self::AlbumMember)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct ResourceRef {
    id: NumericID,
    kind: ResourceKind,
}

impl ResourceRef {
    #[must_use]
    pub(crate) fn id(self) -> NumericID {
        self.id
    }

    #[must_use]
    pub(crate) fn kind(self) -> ResourceKind {
        self.kind
    }

    #[must_use]
    pub(crate) fn new(kind: ResourceKind, id: NumericID) -> Self {
        Self { id, kind }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Resource {
    auth_parent_id: Option<NumericID>,
    entity_id: NumericID,
    id: NumericID,
    kind: ResourceKind,
    owner_id: Option<NumericID>,
    visibility: Visibility,
}

impl Resource {
    #[must_use]
    pub(crate) fn auth_parent_id(&self) -> Option<NumericID> {
        self.auth_parent_id
    }

    #[must_use]
    pub(crate) fn entity_id(&self) -> NumericID {
        self.entity_id
    }

    #[must_use]
    pub(crate) fn from_stored(
        resource_id: NumericID,
        kind: ResourceKind,
        entity_id: NumericID,
        owner_id: Option<NumericID>,
        auth_parent_id: Option<NumericID>,
        visibility: Visibility,
    ) -> Self {
        Self {
            auth_parent_id,
            entity_id,
            kind,
            id: resource_id,
            owner_id,
            visibility,
        }
    }

    #[must_use]
    pub(crate) fn kind(&self) -> ResourceKind {
        self.kind
    }

    #[must_use]
    pub(crate) fn owner_id(&self) -> Option<NumericID> {
        self.owner_id
    }

    #[must_use]
    pub(crate) fn resource_id(&self) -> NumericID {
        self.id
    }

    #[must_use]
    pub(crate) fn visibility(&self) -> Visibility {
        self.visibility
    }

    #[must_use]
    pub(crate) fn with_visibility(&self, visibility: Visibility) -> Self {
        Self {
            visibility,
            ..self.clone()
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ResourceAccess {
    ancestors: Vec<Resource>,
    grants: Vec<Grant>,
    relations: Vec<RelationSource>,
    resource: Resource,
}

impl ResourceAccess {
    #[must_use]
    pub(crate) fn ancestors(&self) -> &[Resource] {
        &self.ancestors
    }

    #[must_use]
    pub(crate) fn grants(&self) -> &[Grant] {
        &self.grants
    }

    #[must_use]
    pub(crate) fn new(
        resource: Resource,
        ancestors: Vec<Resource>,
        grants: Vec<Grant>,
        relations: Vec<RelationSource>,
    ) -> Self {
        Self {
            ancestors,
            grants,
            relations,
            resource,
        }
    }

    #[must_use]
    pub(crate) fn relations(&self) -> &[RelationSource] {
        &self.relations
    }

    #[must_use]
    pub(crate) fn resource(&self) -> &Resource {
        &self.resource
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RelationSource {
    ancestors: Vec<Resource>,
    container: Resource,
    grants: Vec<Grant>,
    kind: ResourceRelationKind,
}

impl RelationSource {
    #[must_use]
    pub(crate) fn ancestors(&self) -> &[Resource] {
        &self.ancestors
    }

    #[must_use]
    pub(crate) fn container(&self) -> &Resource {
        &self.container
    }

    #[must_use]
    pub(crate) fn grants(&self) -> &[Grant] {
        &self.grants
    }

    #[must_use]
    pub(crate) fn kind(&self) -> ResourceRelationKind {
        self.kind
    }

    #[must_use]
    pub(crate) fn new(
        kind: ResourceRelationKind,
        container: Resource,
        ancestors: Vec<Resource>,
        grants: Vec<Grant>,
    ) -> Self {
        Self {
            ancestors,
            container,
            grants,
            kind,
        }
    }
}
