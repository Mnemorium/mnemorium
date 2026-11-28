//! The SQLite row models for `Upload`.

use chrono::NaiveDateTime;

use crate::domain::NumericID;

#[derive(Debug, Clone, sqlx::FromRow)]
pub(crate) struct Upload {
    pub chunk_size: i64,
    pub created_at: NaiveDateTime,
    pub file_name: String,
    pub file_size: i64,
    pub integrity_hash: String,
    pub is_finished: bool,
    pub is_verifying: bool,
    pub mime_type_id: String,
    pub sealed_at: Option<NaiveDateTime>,
    #[sqlx(primary_key)]
    pub upload_id: NumericID,
    pub user_id: NumericID,
}
