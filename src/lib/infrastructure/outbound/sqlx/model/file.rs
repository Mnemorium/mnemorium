//! The SQLite row models for `File`.

use chrono::{NaiveDate, NaiveDateTime};

use crate::domain::NumericID;

#[derive(Debug, Clone, sqlx::FromRow)]
pub(crate) struct File {
    #[sqlx(primary_key)]
    pub file_id: NumericID,
    pub integrity_hash: Option<String>,
    pub is_public: bool,
    pub mime_type_id: String,
    pub modified_at: NaiveDateTime,
    pub origin: String,
    pub path: String,
    pub size_bytes: i64,
    pub uploaded_at: NaiveDate,
    pub user_id: NumericID,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub(crate) struct FileWithOwner {
    #[sqlx(flatten)]
    pub file: File,
    pub owner_id: Option<NumericID>,
    pub owner_is_public: Option<bool>,
    pub owner_kind: Option<String>,
    pub owner_user_id: Option<NumericID>,
}
