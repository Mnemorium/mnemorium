//! The `Action` model.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub(crate) enum Action {
    ChangeRole,
    CreateChild,
    Delete,
    Discover,
    Download,
    EditMetadata,
    ManagePermissions,
    ReplaceCredential,
    ReplaceMedia,
    Share,
    Stream,
    View,
    ViewMetadata,
}

impl Action {
    #[must_use]
    pub(crate) fn as_wire(self) -> &'static str {
        match self {
            Self::ChangeRole => "change_role",
            Self::CreateChild => "create_child",
            Self::Delete => "delete",
            Self::Discover => "discover",
            Self::Download => "download",
            Self::EditMetadata => "edit_metadata",
            Self::ManagePermissions => "manage_permissions",
            Self::ReplaceMedia => "replace_media",
            Self::ReplaceCredential => "replace_credential",
            Self::Share => "share",
            Self::Stream => "stream",
            Self::View => "view",
            Self::ViewMetadata => "view_metadata",
        }
    }

    #[must_use]
    pub(crate) fn from_wire(value: &str) -> Option<Self> {
        Some(match value {
            "change_role" => Self::ChangeRole,
            "create_child" => Self::CreateChild,
            "delete" => Self::Delete,
            "discover" => Self::Discover,
            "download" => Self::Download,
            "edit_metadata" => Self::EditMetadata,
            "manage_permissions" => Self::ManagePermissions,
            "replace_media" => Self::ReplaceMedia,
            "replace_credential" => Self::ReplaceCredential,
            "share" => Self::Share,
            "stream" => Self::Stream,
            "view" => Self::View,
            "view_metadata" => Self::ViewMetadata,
            _ => return None,
        })
    }

    #[must_use]
    pub(crate) fn is_read(self) -> bool {
        matches!(
            self,
            Self::Discover | Self::ViewMetadata | Self::View | Self::Stream | Self::Download
        )
    }
}
