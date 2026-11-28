//! The SQLite row models for `Movie`.

use chrono::NaiveDate;

use crate::domain::NumericID;

#[derive(Debug, Clone, sqlx::FromRow)]
pub(crate) struct MovieRow {
    pub codec: String,
    pub color_id: String,
    pub country_of_origin: Option<String>,
    pub cover_image_id: Option<NumericID>,
    pub duration_ms: f64,
    pub file_id: NumericID,
    pub frame_count: i64,
    pub genres: String,
    pub height: i64,
    #[sqlx(primary_key)]
    pub movie_id: NumericID,
    pub name: String,
    pub plot: String,
    pub release_date: Option<NaiveDate>,
    pub scan_type: String,
    pub video_id: NumericID,
    pub video_scope: Option<String>,
    pub width: i64,
}
