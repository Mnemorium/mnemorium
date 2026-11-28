//! The SQLite row models for `Image`.

use chrono::NaiveDate;

use crate::domain::NumericID;

#[derive(Debug, Clone, Copy, PartialEq, Eq, sqlx::Type)]
#[sqlx(rename_all = "UPPERCASE")]
#[non_exhaustive]
pub(crate) enum Orientation {
    Landscape,
    Portrait,
    Square,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub(crate) struct Image {
    pub created_at: NaiveDate,
    pub file_id: NumericID,
    pub height_px: i64,
    #[sqlx(primary_key)]
    pub image_id: NumericID,
    pub name: String,
    pub orientation: Orientation,
    pub scope: Option<String>,
    pub width_px: i64,
}
