//! The `MediaProbe` port.

use std::future::Future;
use std::path::Path;

use crate::domain::model::{ProbedAudio, ProbedImage, ProbedVideo};
use crate::domain::port::MediaProbeError;

#[cfg_attr(test, mockall::automock)]
pub(crate) trait MediaProbe: Send + Sync {
    fn audio(
        &self,
        path: &Path,
    ) -> impl Future<Output = Result<Option<ProbedAudio>, MediaProbeError>> + Send;

    fn image(
        &self,
        path: &Path,
    ) -> impl Future<Output = Result<Option<ProbedImage>, MediaProbeError>> + Send;

    fn video(
        &self,
        path: &Path,
    ) -> impl Future<Output = Result<Option<ProbedVideo>, MediaProbeError>> + Send;
}
