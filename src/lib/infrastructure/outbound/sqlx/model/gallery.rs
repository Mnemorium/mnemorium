//! The SQLite row models for `Gallery`.

use chrono::NaiveDateTime;

use crate::domain::NumericID;

#[derive(Debug, Clone, sqlx::FromRow)]
pub(crate) struct Gallery {
    pub created_at: NaiveDateTime,
    #[sqlx(primary_key)]
    pub gallery_id: NumericID,
    pub is_public: bool,
    pub last_modified_at: NaiveDateTime,
    pub name: String,
    pub user_id: Option<NumericID>,
}
