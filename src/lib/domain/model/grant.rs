//! The `Grant` model.

use super::action::Action;
use super::principal::Principal;
use super::resource::ResourceKind;
use super::role::ResourceRole;
use super::user::Role;
use crate::domain::NumericID;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub(crate) enum GrantEffect {
    Allow,
    Deny,
}

impl GrantEffect {
    #[must_use]
    pub(crate) fn as_wire(self) -> &'static str {
        match self {
            Self::Allow => "ALLOW",
            Self::Deny => "DENY",
        }
    }

    #[must_use]
    pub(crate) fn from_wire(value: &str) -> Option<Self> {
        match value {
            "ALLOW" => Some(Self::Allow),
            "DENY" => Some(Self::Deny),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub(crate) enum ChildKind {
    Admin,
    All,
    Audio,
    Episode,
    File,
    Gallery,
    GalleryItem,
    Image,
    Movie,
    MusicAlbum,
    MusicGroup,
    MusicMedium,
    MusicPlaylist,
    MusicRecording,
    Season,
    Series,
    Upload,
    User,
    Video,
}

impl ChildKind {
    #[must_use]
    pub(crate) fn as_wire(self) -> &'static str {
        match self {
            Self::Admin => "ADMIN",
            Self::All => "ALL",
            Self::Audio => "AUDIO",
            Self::Episode => "EPISODE",
            Self::File => "FILE",
            Self::Gallery => "GALLERY",
            Self::GalleryItem => "GALLERY_ITEM",
            Self::Image => "IMAGE",
            Self::Movie => "MOVIE",
            Self::MusicAlbum => "MUSIC_ALBUM",
            Self::MusicGroup => "MUSIC_GROUP",
            Self::MusicMedium => "MUSIC_MEDIUM",
            Self::MusicPlaylist => "MUSIC_PLAYLIST",
            Self::MusicRecording => "MUSIC_RECORDING",
            Self::Season => "SEASON",
            Self::Series => "SERIES",
            Self::Upload => "UPLOAD",
            Self::User => "USER",
            Self::Video => "VIDEO",
        }
    }

    #[must_use]
    pub(crate) fn covers(self, requested: Self) -> bool {
        self == Self::All || self == requested
    }

    #[must_use]
    pub(crate) fn from_wire(value: &str) -> Option<Self> {
        Some(match value {
            "ADMIN" => Self::Admin,
            "ALL" => Self::All,
            "AUDIO" => Self::Audio,
            "EPISODE" => Self::Episode,
            "FILE" => Self::File,
            "GALLERY" => Self::Gallery,
            "GALLERY_ITEM" => Self::GalleryItem,
            "IMAGE" => Self::Image,
            "MOVIE" => Self::Movie,
            "MUSIC_ALBUM" => Self::MusicAlbum,
            "MUSIC_GROUP" => Self::MusicGroup,
            "MUSIC_MEDIUM" => Self::MusicMedium,
            "MUSIC_PLAYLIST" => Self::MusicPlaylist,
            "MUSIC_RECORDING" => Self::MusicRecording,
            "SEASON" => Self::Season,
            "SERIES" => Self::Series,
            "UPLOAD" => Self::Upload,
            "USER" => Self::User,
            "VIDEO" => Self::Video,
            _ => return None,
        })
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum GrantError {
    #[error("an Admin child is not grantable")]
    AdminNotGrantable,
    #[error("an asset kind is not grantable")]
    AssetNotGrantable,
    #[error("the owner role is not grantable to a user")]
    OwnerNotGrantable,
    #[error("the root holds no stored grant")]
    RootNotStorable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Grant {
    child_kind: ChildKind,
    effect: GrantEffect,
    id: NumericID,
    principal: Principal,
    resource_id: NumericID,
    role: ResourceRole,
}

impl Grant {
    #[must_use]
    pub(crate) fn applies_to(&self, caller_id: NumericID, caller_role: Role) -> bool {
        match self.principal {
            Principal::Role(role) => role == caller_role,
            Principal::User(id) => id == caller_id,
            Principal::Root => false,
        }
    }

    #[must_use]
    pub(crate) fn child_kind(&self) -> ChildKind {
        self.child_kind
    }

    #[must_use]
    pub(crate) fn effect(&self) -> GrantEffect {
        self.effect
    }

    #[must_use]
    pub(crate) fn from_stored(
        grant_id: NumericID,
        principal: Principal,
        resource_id: NumericID,
        role: ResourceRole,
        child_kind: ChildKind,
        effect: GrantEffect,
    ) -> Self {
        Self {
            child_kind,
            effect,
            id: grant_id,
            principal,
            resource_id,
            role,
        }
    }

    #[must_use]
    pub(crate) fn id(&self) -> NumericID {
        self.id
    }

    #[must_use]
    pub(crate) fn is_role(&self) -> bool {
        matches!(self.principal, Principal::Role(_))
    }

    #[must_use]
    pub(crate) fn matches(&self, action: Action, child_kind: Option<ChildKind>) -> bool {
        if !self.role.includes(action) {
            return false;
        }
        if action != Action::CreateChild {
            return true;
        }
        let requested = child_kind.unwrap_or(ChildKind::All);
        self.child_kind.covers(requested)
    }

    #[must_use]
    pub(crate) fn principal(&self) -> Principal {
        self.principal
    }

    #[must_use]
    pub(crate) fn resource_id(&self) -> NumericID {
        self.resource_id
    }

    #[must_use]
    pub(crate) fn role(&self) -> ResourceRole {
        self.role
    }

    pub(crate) fn try_new(
        principal: Principal,
        resource_id: NumericID,
        role: ResourceRole,
        child_kind: ChildKind,
        effect: GrantEffect,
    ) -> Result<Self, GrantError> {
        if principal.is_root() {
            return Err(GrantError::RootNotStorable);
        }
        if child_kind == ChildKind::Admin {
            return Err(GrantError::AdminNotGrantable);
        }
        if matches!(principal, Principal::User(_)) && !role.is_grantable_by_user() {
            return Err(GrantError::OwnerNotGrantable);
        }
        Ok(Self::from_stored(
            0,
            principal,
            resource_id,
            role,
            child_kind,
            effect,
        ))
    }

    pub(crate) fn try_new_on(
        resource_kind: ResourceKind,
        principal: Principal,
        resource_id: NumericID,
        role: ResourceRole,
        child_kind: ChildKind,
        effect: GrantEffect,
    ) -> Result<Self, GrantError> {
        if resource_kind.is_asset() {
            return Err(GrantError::AssetNotGrantable);
        }
        Self::try_new(principal, resource_id, role, child_kind, effect)
    }
}
