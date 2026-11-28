//! The inbound adapters: REST and the media-ingest driver.

mod media_ingest;
pub(crate) mod rest;
mod upload_reaper;

pub(crate) use self::media_ingest::MediaIngestRunner;
pub(crate) use self::upload_reaper::UploadReaperRunner;
