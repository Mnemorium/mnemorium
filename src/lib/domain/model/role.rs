//! The `Role` model.

use super::action::Action;

const CONTRIBUTOR: [Action; 5] = [
    Action::Discover,
    Action::ViewMetadata,
    Action::View,
    Action::Stream,
    Action::CreateChild,
];

const DOWNLOADER: [Action; 5] = [
    Action::Discover,
    Action::ViewMetadata,
    Action::View,
    Action::Stream,
    Action::Download,
];

const EDITOR: [Action; 7] = [
    Action::Discover,
    Action::ViewMetadata,
    Action::View,
    Action::Stream,
    Action::CreateChild,
    Action::EditMetadata,
    Action::ReplaceMedia,
];

const MANAGER: [Action; 9] = [
    Action::Discover,
    Action::ViewMetadata,
    Action::View,
    Action::Stream,
    Action::CreateChild,
    Action::EditMetadata,
    Action::ReplaceMedia,
    Action::Share,
    Action::Delete,
];

const OWNER: [Action; 10] = [
    Action::Discover,
    Action::ViewMetadata,
    Action::View,
    Action::Stream,
    Action::CreateChild,
    Action::EditMetadata,
    Action::ReplaceMedia,
    Action::Share,
    Action::Delete,
    Action::ManagePermissions,
];

const VIEWER: [Action; 4] = [
    Action::Discover,
    Action::ViewMetadata,
    Action::View,
    Action::Stream,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub(crate) enum ResourceRole {
    Contributor,
    Downloader,
    Editor,
    Manager,
    Owner,
    Viewer,
}

impl ResourceRole {
    #[must_use]
    pub(crate) fn actions(self) -> &'static [Action] {
        match self {
            Self::Viewer => &VIEWER,
            Self::Downloader => &DOWNLOADER,
            Self::Contributor => &CONTRIBUTOR,
            Self::Editor => &EDITOR,
            Self::Manager => &MANAGER,
            Self::Owner => &OWNER,
        }
    }

    #[must_use]
    pub(crate) fn as_wire(self) -> &'static str {
        match self {
            Self::Viewer => "VIEWER",
            Self::Downloader => "DOWNLOADER",
            Self::Contributor => "CONTRIBUTOR",
            Self::Editor => "EDITOR",
            Self::Manager => "MANAGER",
            Self::Owner => "OWNER",
        }
    }

    #[must_use]
    pub(crate) fn from_wire(value: &str) -> Option<Self> {
        match value {
            "VIEWER" => Some(Self::Viewer),
            "DOWNLOADER" => Some(Self::Downloader),
            "CONTRIBUTOR" => Some(Self::Contributor),
            "EDITOR" => Some(Self::Editor),
            "MANAGER" => Some(Self::Manager),
            "OWNER" => Some(Self::Owner),
            _ => None,
        }
    }

    #[must_use]
    pub(crate) fn includes(self, action: Action) -> bool {
        self.actions().contains(&action)
    }

    #[must_use]
    pub(crate) fn is_grantable_by_user(self) -> bool {
        self != Self::Owner
    }
}
