//! The `Gallery` model.

use chrono::NaiveDateTime;

use crate::domain::NumericID;

const DEFAULT_GALLERY_ID: NumericID = 0;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Gallery {
    created_at: NaiveDateTime,
    id: NumericID,
    is_public: bool,
    last_modified_at: NaiveDateTime,
    name: String,
    user_id: Option<NumericID>,
}

impl Gallery {
    #[must_use]
    pub(crate) fn created_at(&self) -> NaiveDateTime {
        self.created_at
    }

    #[must_use]
    pub(crate) fn id(&self) -> NumericID {
        self.id
    }

    #[must_use]
    pub(crate) fn is_public(&self) -> bool {
        self.is_public
    }

    #[must_use]
    pub(crate) fn is_system(&self) -> bool {
        self.id == DEFAULT_GALLERY_ID
    }

    #[must_use]
    pub(crate) fn last_modified_at(&self) -> NaiveDateTime {
        self.last_modified_at
    }

    #[must_use]
    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    #[must_use]
    pub(crate) fn new(
        gallery_id: NumericID,
        user_id: Option<NumericID>,
        name: String,
        is_public: bool,
        created_at: NaiveDateTime,
        last_modified_at: NaiveDateTime,
    ) -> Self {
        Self {
            created_at,
            id: gallery_id,
            is_public,
            last_modified_at,
            name,
            user_id,
        }
    }

    pub(crate) fn touch(&mut self, last_modified_at: NaiveDateTime) {
        self.last_modified_at = last_modified_at;
    }

    #[must_use]
    pub(crate) fn user_id(&self) -> Option<NumericID> {
        self.user_id
    }
}
