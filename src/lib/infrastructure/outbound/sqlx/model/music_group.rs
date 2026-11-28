//! The SQLite row models for `MusicGroup`.

use crate::domain::NumericID;

#[derive(Debug, Clone, sqlx::FromRow)]
pub(crate) struct MusicGroupRow {
    pub cover_image_id: Option<NumericID>,
    #[sqlx(primary_key)]
    pub music_group_id: NumericID,
    pub stage_name: String,
}
