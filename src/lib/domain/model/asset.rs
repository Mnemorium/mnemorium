//! The `Asset` model.

use crate::domain::NumericID;
use crate::domain::model::ResourceRef;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) enum AssetOwner {
    Library,
    Resource(ProtectedResource),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ProtectedResource {
    is_public: bool,
    owner_id: Option<NumericID>,
    reference: ResourceRef,
}

impl ProtectedResource {
    #[must_use]
    pub(crate) fn new(
        reference: ResourceRef,
        owner_id: Option<NumericID>,
        is_public: bool,
    ) -> Self {
        Self {
            is_public,
            owner_id,
            reference,
        }
    }
}
