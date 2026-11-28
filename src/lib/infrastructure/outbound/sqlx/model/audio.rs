//! The SQLite row models for `Audio`.

use crate::domain::NumericID;

#[derive(Debug, Clone, sqlx::FromRow)]
pub(crate) struct Audio {
    #[sqlx(primary_key)]
    pub audio_id: NumericID,
    pub bit_depth: Option<i64>,
    pub block_size: Option<i64>,
    pub codec: String,
    pub duration_ms: Option<f64>,
    pub file_id: NumericID,
    pub name: String,
    pub sample_rate_hz: Option<f64>,
}
