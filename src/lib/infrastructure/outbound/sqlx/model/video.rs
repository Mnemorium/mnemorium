//! The SQLite row models for `Video`.

use crate::domain::NumericID;
use crate::domain::model::ScanType as DomainScanType;

#[derive(Debug, Clone, Copy, PartialEq, Eq, sqlx::Type)]
#[sqlx(rename_all = "UPPERCASE")]
#[non_exhaustive]
pub(crate) enum ScanType {
    Interlaced,
    Mbaff,
    Paff,
    Progressive,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub(crate) struct Video {
    pub codec: String,
    pub color_id: String,
    pub duration_ms: f64,
    pub file_id: NumericID,
    pub frame_count: i64,
    pub height: i64,
    pub scan_type: ScanType,
    pub scope: Option<String>,
    #[sqlx(primary_key)]
    pub video_id: NumericID,
    pub width: i64,
}

#[must_use]
pub(crate) fn parse_scan_type(value: &str) -> Option<DomainScanType> {
    match value {
        "INTERLACED" => Some(DomainScanType::Interlaced),
        "MBAFF" => Some(DomainScanType::Mbaff),
        "PAFF" => Some(DomainScanType::Paff),
        "PROGRESSIVE" => Some(DomainScanType::Progressive),
        _ => None,
    }
}
