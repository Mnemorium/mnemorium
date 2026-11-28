//! The SQLite row models for `MusicAlbum`.

use chrono::NaiveDate;

use crate::domain::NumericID;

#[derive(Debug, Clone, sqlx::FromRow)]
pub(crate) struct MusicAlbumSummaryRow {
    pub cover_image_id: Option<NumericID>,
    pub genres: String,
    #[sqlx(primary_key)]
    pub music_album_id: NumericID,
    pub music_group_id: NumericID,
    pub name: String,
    pub production_type: Option<String>,
    pub release_date: Option<NaiveDate>,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub(crate) struct MusicMediumTrackCountRow {
    pub medium_index: i64,
    pub medium_type: String,
    pub music_album_id: NumericID,
    pub tracks: u64,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub(crate) struct MusicAlbumRow {
    pub audio_id: Option<NumericID>,
    pub cover_image_id: Option<NumericID>,
    pub file_id: Option<NumericID>,
    pub genres: String,
    pub isrc_code: Option<String>,
    pub medium_index: Option<i64>,
    pub medium_type: Option<String>,
    #[sqlx(primary_key)]
    pub music_album_id: NumericID,
    pub music_group_id: NumericID,
    pub music_medium_id: Option<NumericID>,
    pub music_recording_id: Option<NumericID>,
    pub name: String,
    pub production_type: Option<String>,
    pub recording_name: Option<String>,
    pub release_date: Option<NaiveDate>,
    pub track_index: Option<i64>,
}
