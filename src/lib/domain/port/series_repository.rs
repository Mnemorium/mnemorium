//! The `SeriesRepository` port.

use std::future::Future;

use crate::domain::NumericID;
use crate::domain::model::{Episode, EpisodeIndex, Season, Series};
use crate::domain::port::RepositoryError;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct SeriesFilter {
    pub id: Option<NumericID>,
    pub name: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct EpisodeFilter {
    pub index: Option<EpisodeIndex>,
    pub name: Option<String>,
    pub video_id: Option<NumericID>,
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait SeriesRepository: Send + Sync {
    fn create(
        &mut self,
        series: Series,
    ) -> impl Future<Output = Result<Series, RepositoryError>> + Send;

    fn delete_episode(
        &mut self,
        filter: &EpisodeFilter,
    ) -> impl Future<Output = Result<bool, RepositoryError>> + Send;

    fn episode_id(
        &mut self,
        series_id: NumericID,
        season_index: u32,
        episode_index: u32,
    ) -> impl Future<Output = Result<Option<NumericID>, RepositoryError>> + Send;

    fn save(
        &mut self,
        series: Series,
    ) -> impl Future<Output = Result<Series, RepositoryError>> + Send;

    fn save_episode(
        &mut self,
        series_id: NumericID,
        season_index: u32,
        episode: Episode,
    ) -> impl Future<Output = Result<Option<Episode>, RepositoryError>> + Send;

    fn save_season(
        &mut self,
        series_id: NumericID,
        season: Season,
    ) -> impl Future<Output = Result<Option<Season>, RepositoryError>> + Send;

    fn search(
        &mut self,
        filter: &SeriesFilter,
    ) -> impl Future<Output = Result<Vec<Series>, RepositoryError>> + Send;

    fn search_episodes(
        &mut self,
        filter: &EpisodeFilter,
    ) -> impl Future<Output = Result<Vec<Episode>, RepositoryError>> + Send;

    fn season_id(
        &mut self,
        series_id: NumericID,
        season_index: u32,
    ) -> impl Future<Output = Result<Option<NumericID>, RepositoryError>> + Send;
}

#[cfg(test)]
impl<T: SeriesRepository + ?Sized> SeriesRepository for &mut T {
    fn create(
        &mut self,
        series: Series,
    ) -> impl Future<Output = Result<Series, RepositoryError>> + Send {
        (**self).create(series)
    }
    fn delete_episode(
        &mut self,
        filter: &EpisodeFilter,
    ) -> impl Future<Output = Result<bool, RepositoryError>> + Send {
        (**self).delete_episode(filter)
    }

    fn episode_id(
        &mut self,
        series_id: NumericID,
        season_index: u32,
        episode_index: u32,
    ) -> impl Future<Output = Result<Option<NumericID>, RepositoryError>> + Send {
        (**self).episode_id(series_id, season_index, episode_index)
    }

    fn save(
        &mut self,
        series: Series,
    ) -> impl Future<Output = Result<Series, RepositoryError>> + Send {
        (**self).save(series)
    }

    fn save_episode(
        &mut self,
        series_id: NumericID,
        season_index: u32,
        episode: Episode,
    ) -> impl Future<Output = Result<Option<Episode>, RepositoryError>> + Send {
        (**self).save_episode(series_id, season_index, episode)
    }

    fn save_season(
        &mut self,
        series_id: NumericID,
        season: Season,
    ) -> impl Future<Output = Result<Option<Season>, RepositoryError>> + Send {
        (**self).save_season(series_id, season)
    }

    fn search(
        &mut self,
        filter: &SeriesFilter,
    ) -> impl Future<Output = Result<Vec<Series>, RepositoryError>> + Send {
        (**self).search(filter)
    }

    fn search_episodes(
        &mut self,
        filter: &EpisodeFilter,
    ) -> impl Future<Output = Result<Vec<Episode>, RepositoryError>> + Send {
        (**self).search_episodes(filter)
    }

    fn season_id(
        &mut self,
        series_id: NumericID,
        season_index: u32,
    ) -> impl Future<Output = Result<Option<NumericID>, RepositoryError>> + Send {
        (**self).season_id(series_id, season_index)
    }
}
