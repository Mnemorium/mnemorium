//! The `AudioRepository` port.

use std::future::Future;

use crate::domain::NumericID;
use crate::domain::model::Audio;
use crate::domain::port::RepositoryError;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct AudioFilter {
    pub file_id: Option<NumericID>,
    pub id: Option<NumericID>,
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait AudioRepository: Send + Sync {
    fn create(
        &mut self,
        audio: Audio,
    ) -> impl Future<Output = Result<Audio, RepositoryError>> + Send;

    fn delete(
        &mut self,
        filter: &AudioFilter,
    ) -> impl Future<Output = Result<bool, RepositoryError>> + Send;

    fn search(
        &mut self,
        filter: &AudioFilter,
    ) -> impl Future<Output = Result<Vec<Audio>, RepositoryError>> + Send;
}

#[cfg(test)]
impl<T: AudioRepository + ?Sized> AudioRepository for &mut T {
    fn create(
        &mut self,
        audio: Audio,
    ) -> impl Future<Output = Result<Audio, RepositoryError>> + Send {
        (**self).create(audio)
    }

    fn delete(
        &mut self,
        filter: &AudioFilter,
    ) -> impl Future<Output = Result<bool, RepositoryError>> + Send {
        (**self).delete(filter)
    }

    fn search(
        &mut self,
        filter: &AudioFilter,
    ) -> impl Future<Output = Result<Vec<Audio>, RepositoryError>> + Send {
        (**self).search(filter)
    }
}
