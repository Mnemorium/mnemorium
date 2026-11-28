//! The SQLite row models for `GalleryItem`.

use chrono::NaiveDateTime;

use crate::domain::NumericID;

#[derive(Debug, Clone, sqlx::FromRow)]
pub(crate) struct GalleryItem {
    pub added_at: NaiveDateTime,
    pub gallery_id: NumericID,
    #[sqlx(primary_key)]
    pub gallery_item_id: NumericID,
    pub image_id: Option<NumericID>,
    pub item_index: i64,
    pub video_id: Option<NumericID>,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub(crate) struct GalleryItemDetail {
    pub added_at: NaiveDateTime,
    pub file_id: NumericID,
    pub gallery_id: NumericID,
    #[sqlx(primary_key)]
    pub gallery_item_id: NumericID,
    pub image_id: Option<NumericID>,
    pub item_index: i64,
    pub name: String,
    pub video_id: Option<NumericID>,
}
