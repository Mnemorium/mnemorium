//! The SQLite row models for `MusicPlaylist`.

use chrono::NaiveDateTime;

use crate::domain::NumericID;

#[derive(Debug, Clone, sqlx::FromRow)]
pub(crate) struct MusicPlaylistRow {
    pub audio_id: Option<NumericID>,
    pub cover_image_id: Option<NumericID>,
    pub created_at: NaiveDateTime,
    pub file_id: Option<NumericID>,
    pub is_public: bool,
    pub isrc_code: Option<String>,
    pub last_modified_at: NaiveDateTime,
    #[sqlx(primary_key)]
    pub music_playlist_id: NumericID,
    pub music_recording_id: Option<NumericID>,
    pub name: String,
    pub recording_name: Option<String>,
    pub track_index: Option<i64>,
    pub user_id: NumericID,
}
