//! The application layer: the authorization, backing-file and cover rules and the use cases.

mod authorization;
mod backing_file;
mod cover;
mod field_update;
mod holder;
mod playlist;
pub(crate) mod port;
pub(crate) mod use_case;

pub(crate) use self::authorization::{allows, authorize};
pub(crate) use self::backing_file::detach_backing_file;
pub(crate) use self::cover::{
    CoverAttachError, attach as attach_cover, ensure_holder, is_viewable as cover_is_viewable,
};
pub(crate) use self::field_update::FieldUpdate;
pub(crate) use self::holder::{HolderError, adopt_asset, ensure_resource};
pub(crate) use self::playlist::{OwnerScope, prune_playlists_for, readable_view};
