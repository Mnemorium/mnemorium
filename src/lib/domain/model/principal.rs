//! The `Principal` model.

use super::user::Role;
use crate::domain::NumericID;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub(crate) enum Principal {
    Role(Role),
    Root,
    User(NumericID),
}

impl Principal {
    #[must_use]
    pub(crate) fn is_root(self) -> bool {
        self == Self::Root
    }
}
