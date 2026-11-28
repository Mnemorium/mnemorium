//! The SQLite row models for `Series`.

use chrono::NaiveDate;

use crate::domain::NumericID;

#[derive(Debug, Clone, sqlx::FromRow)]
pub(crate) struct SeriesRow {
    pub air_date: Option<NaiveDate>,
    pub codec: Option<String>,
    pub color_id: Option<String>,
    pub country_of_origin: Option<String>,
    pub cover_image_id: Option<NumericID>,
    pub duration_ms: Option<f64>,
    pub episode_index: Option<i64>,
    pub episode_name: Option<String>,
    pub episode_plot: Option<String>,
    pub file_id: Option<NumericID>,
    pub first_air_date: Option<NaiveDate>,
    pub frame_count: Option<i64>,
    pub genres: String,
    pub height: Option<i64>,
    pub name: String,
    pub plot: String,
    pub scan_type: Option<String>,
    pub season_cover_image_id: Option<NumericID>,
    pub season_id: Option<NumericID>,
    pub season_index: Option<i64>,
    pub season_name: Option<String>,
    #[sqlx(primary_key)]
    pub series_id: NumericID,
    pub video_id: Option<NumericID>,
    pub video_scope: Option<String>,
    pub width: Option<i64>,
}
