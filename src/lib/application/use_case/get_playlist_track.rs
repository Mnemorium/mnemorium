//! The `GetPlaylistTrack` use case.

use crate::application::authorization::authorize;
use crate::application::readable_view;
use crate::domain::model::{ResourceKind, ResourceRef};
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use crate::application::port::{
    GetPlaylistTrackCommand, GetPlaylistTrackError, GetPlaylistTrackResponse,
    GetPlaylistTrackUseCase,
};
use crate::domain::model::Action;
use crate::domain::port::{
    IdentityUnitOfWork, LibraryUnitOfWork, MusicPlaylistFilter, MusicPlaylistRepository as _,
    UnitOfWork as _, UnitOfWorkFactory, UserFilter, UserRepository as _, UserUnitOfWork,
};

pub(crate) struct GetPlaylistTrack<F> {
    unit_of_work_factory: Arc<F>,
}

impl<F: UnitOfWorkFactory> GetPlaylistTrack<F> {
    #[must_use]
    pub(crate) fn new(unit_of_work_factory: Arc<F>) -> Self {
        Self {
            unit_of_work_factory,
        }
    }
}

impl<F> GetPlaylistTrackUseCase for GetPlaylistTrack<F>
where
    F: UnitOfWorkFactory,
    F::Uow: IdentityUnitOfWork + LibraryUnitOfWork + UserUnitOfWork,
{
    fn execute<'future>(
        &'future self,
        command: GetPlaylistTrackCommand,
    ) -> Pin<
        Box<
            dyn Future<Output = Result<GetPlaylistTrackResponse, GetPlaylistTrackError>>
                + Send
                + 'future,
        >,
    > {
        let unit_of_work_factory = Arc::clone(&self.unit_of_work_factory);

        Box::pin(async move {
            let mut unit_of_work = unit_of_work_factory
                .begin()
                .await
                .map_err(|error| GetPlaylistTrackError::Unknown(error.into()))?;

            let result = async {
                let caller = unit_of_work
                    .users()
                    .search(&UserFilter {
                        id: Some(command.caller_id()),
                        ..UserFilter::default()
                    })
                    .await
                    .map_err(|error| GetPlaylistTrackError::Unknown(error.into()))?
                    .into_iter()
                    .next()
                    .ok_or(GetPlaylistTrackError::NoSuchCaller)?;

                let playlist = unit_of_work
                    .music_playlists()
                    .search(&MusicPlaylistFilter {
                        id: Some(command.playlist_id()),
                        ..MusicPlaylistFilter::default()
                    })
                    .await
                    .map_err(|error| GetPlaylistTrackError::Unknown(error.into()))?
                    .into_iter()
                    .next()
                    .ok_or(GetPlaylistTrackError::NoSuchPlaylist)?;

                authorize(
                    &mut unit_of_work.resources(),
                    &caller,
                    ResourceRef::new(ResourceKind::MusicPlaylist, playlist.id()),
                    Action::View,
                    None,
                )
                .await
                .map_err(|_| GetPlaylistTrackError::NoSuchPlaylist)?;

                let visible = readable_view(&mut unit_of_work, &caller, playlist)
                    .await
                    .map_err(|error| GetPlaylistTrackError::Unknown(anyhow::Error::new(error)))?;
                let track = visible
                    .tracks()
                    .iter()
                    .find(|track| track.index().playlist_index() == Some(command.track_index()))
                    .cloned()
                    .ok_or(GetPlaylistTrackError::NoSuchTrack)?;

                Ok(GetPlaylistTrackResponse::new(command.playlist_id(), track))
            }
            .await;

            match result {
                Ok(value) => {
                    unit_of_work
                        .commit()
                        .await
                        .map_err(|error| GetPlaylistTrackError::Unknown(error.into()))?;
                    Ok(value)
                }
                Err(error) => {
                    let _rollback = unit_of_work.rollback().await;
                    Err(error)
                }
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::model::{
        MusicPlaylist, MusicRecording, Resource, ResourceAccess, ResourceKind, Role, TrackIndex,
        User, Visibility,
    };

    use crate::domain::port::{
        MockMusicPlaylistRepository, MockResourceRepository, MockUserRepository, RepositoryError,
    };

    use crate::test_helpers::*;
    use chrono::NaiveDateTime;
    use std::error::Error;
    use std::sync::atomic::Ordering;

    type UseCase = GetPlaylistTrack<TestFactory>;

    fn track(recording_id: i64, index: u32) -> Result<MusicRecording, Box<dyn Error>> {
        Ok(MusicRecording::try_new(
            recording_id,
            Some(format!("track {recording_id}")),
            None,
            recording_id,
            recording_id,
            None,
            TrackIndex::PlaylistIndex(index),
        )?)
    }

    fn playlist(
        id: i64,
        user_id: i64,
        is_public: bool,
        tracks: Vec<MusicRecording>,
    ) -> MusicPlaylist {
        MusicPlaylist::new(
            id,
            "Mix".to_owned(),
            NaiveDateTime::default(),
            NaiveDateTime::default(),
            user_id,
            is_public,
            None,
            tracks,
        )
    }

    #[tokio::test]
    async fn get_playlist_track_returns_the_addressed_track() -> Result<(), Box<dyn Error>> {
        // Arrange
        let mut users = MockUserRepository::new();
        (move |users: &mut MockUserRepository,
               caller_id: i64,
               role: Role|
              -> Result<(), Box<dyn Error>> {
            let caller = User::try_new(caller_id, "caller".to_owned(), None, caller_id, role)?;
            users
                .expect_search()
                .times(1)
                .withf(move |filter| filter.id == Some(caller_id))
                .return_once(move |_| Box::pin(async move { Ok(vec![caller]) }));
            Ok(())
        })(&mut users, 4, Role::Standard)?;
        let mut playlists = MockMusicPlaylistRepository::new();
        (move |playlists: &mut MockMusicPlaylistRepository, playlist: MusicPlaylist| {
            let playlist_id = playlist.id();
            playlists
                .expect_search()
                .times(1)
                .withf(move |filter| filter.id == Some(playlist_id))
                .return_once(move |_| Box::pin(async move { Ok(vec![playlist]) }));
        })(
            &mut playlists,
            playlist(3, 4, false, vec![track(30, 0)?, track(31, 2)?]),
        );
        let harness = (move |users: MockUserRepository,
                             playlists: MockMusicPlaylistRepository|
              -> GalleryFactoryHarness {
            let unit_of_work = TestUnitOfWork {
                music_playlists: playlists,
                users,
                ..TestUnitOfWork::default()
            };
            GalleryFactoryHarness::new(unit_of_work)
        })(users, playlists);
        let use_case: UseCase = GetPlaylistTrack::new(Arc::clone(&harness.factory));

        // Act
        let response = use_case
            .execute(GetPlaylistTrackCommand::new(4, 3, 2))
            .await?;

        // Assert
        assert_eq!(response.playlist_id(), 3);
        assert_eq!(response.track().index().playlist_index(), Some(2));
        assert_eq!(response.track().id(), 31);
        assert!(harness.committed.load(Ordering::SeqCst));
        Ok(())
    }

    // proves: SCN-MUSIC-022-C — Negative
    #[tokio::test]
    async fn get_playlist_track_unreadable_index_returns_no_such_track()
    -> Result<(), Box<dyn Error>> {
        // Arrange
        let mut users = MockUserRepository::new();
        (move |users: &mut MockUserRepository,
               caller_id: i64,
               role: Role|
              -> Result<(), Box<dyn Error>> {
            let caller = User::try_new(caller_id, "caller".to_owned(), None, caller_id, role)?;
            users
                .expect_search()
                .times(1)
                .withf(move |filter| filter.id == Some(caller_id))
                .return_once(move |_| Box::pin(async move { Ok(vec![caller]) }));
            Ok(())
        })(&mut users, 4, Role::Standard)?;
        let mut playlists = MockMusicPlaylistRepository::new();
        (move |playlists: &mut MockMusicPlaylistRepository, playlist: MusicPlaylist| {
            let playlist_id = playlist.id();
            playlists
                .expect_search()
                .times(1)
                .withf(move |filter| filter.id == Some(playlist_id))
                .return_once(move |_| Box::pin(async move { Ok(vec![playlist]) }));
        })(
            &mut playlists,
            playlist(3, 4, false, vec![track(30, 0)?, track(31, 1)?]),
        );
        let mut resources = MockResourceRepository::new();
        resources.expect_search().returning(|filter, caller| {
            let kind = filter.kind.unwrap_or(ResourceKind::MusicPlaylist);
            let id = filter.entity_id.unwrap_or_default();
            let (owner, visibility) = match (kind, id) {
                (ResourceKind::MusicPlaylist, 3) => (Some(caller.id()), Visibility::Private),
                (ResourceKind::MusicRecording, 30) => (None, Visibility::Public),
                _ => (None, Visibility::Private),
            };
            let resource = Resource::from_stored(id, kind, id, owner, None, visibility);
            Box::pin(async move {
                Ok(vec![ResourceAccess::new(
                    resource,
                    Vec::new(),
                    Vec::new(),
                    Vec::new(),
                )])
            })
        });
        let harness = (move |users: MockUserRepository,
                             playlists: MockMusicPlaylistRepository,
                             resources: MockResourceRepository|
              -> GalleryFactoryHarness {
            let unit_of_work = TestUnitOfWork {
                music_playlists: playlists,
                resources,
                users,
                ..TestUnitOfWork::default()
            };
            GalleryFactoryHarness::new(unit_of_work)
        })(users, playlists, resources);
        let use_case: UseCase = GetPlaylistTrack::new(Arc::clone(&harness.factory));

        // Act
        let result = use_case
            .execute(GetPlaylistTrackCommand::new(4, 3, 1))
            .await;

        // Assert
        assert!(matches!(result, Err(GetPlaylistTrackError::NoSuchTrack)));
        Ok(())
    }

    #[tokio::test]
    async fn get_playlist_track_missing_index_returns_no_such_track() -> Result<(), Box<dyn Error>>
    {
        // Arrange
        let mut users = MockUserRepository::new();
        (move |users: &mut MockUserRepository,
               caller_id: i64,
               role: Role|
              -> Result<(), Box<dyn Error>> {
            let caller = User::try_new(caller_id, "caller".to_owned(), None, caller_id, role)?;
            users
                .expect_search()
                .times(1)
                .withf(move |filter| filter.id == Some(caller_id))
                .return_once(move |_| Box::pin(async move { Ok(vec![caller]) }));
            Ok(())
        })(&mut users, 4, Role::Standard)?;
        let mut playlists = MockMusicPlaylistRepository::new();
        (move |playlists: &mut MockMusicPlaylistRepository, playlist: MusicPlaylist| {
            let playlist_id = playlist.id();
            playlists
                .expect_search()
                .times(1)
                .withf(move |filter| filter.id == Some(playlist_id))
                .return_once(move |_| Box::pin(async move { Ok(vec![playlist]) }));
        })(&mut playlists, playlist(3, 4, false, vec![track(30, 0)?]));
        let harness = (move |users: MockUserRepository,
                             playlists: MockMusicPlaylistRepository|
              -> GalleryFactoryHarness {
            let unit_of_work = TestUnitOfWork {
                music_playlists: playlists,
                users,
                ..TestUnitOfWork::default()
            };
            GalleryFactoryHarness::new(unit_of_work)
        })(users, playlists);
        let use_case: UseCase = GetPlaylistTrack::new(Arc::clone(&harness.factory));

        // Act
        let result = use_case
            .execute(GetPlaylistTrackCommand::new(4, 3, 5))
            .await;

        // Assert
        assert!(matches!(result, Err(GetPlaylistTrackError::NoSuchTrack)));
        assert!(harness.rolled_back.load(Ordering::SeqCst));
        Ok(())
    }
    #[tokio::test]
    async fn get_playlist_track_unknown_playlist_returns_no_such_playlist()
    -> Result<(), Box<dyn Error>> {
        // Arrange
        let mut users = MockUserRepository::new();
        (move |users: &mut MockUserRepository,
               caller_id: i64,
               role: Role|
              -> Result<(), Box<dyn Error>> {
            let caller = User::try_new(caller_id, "caller".to_owned(), None, caller_id, role)?;
            users
                .expect_search()
                .times(1)
                .withf(move |filter| filter.id == Some(caller_id))
                .return_once(move |_| Box::pin(async move { Ok(vec![caller]) }));
            Ok(())
        })(&mut users, 1, Role::Standard)?;
        let mut playlists = MockMusicPlaylistRepository::new();
        playlists
            .expect_search()
            .times(1)
            .returning(|_| Box::pin(async { Ok(Vec::new()) }));
        let harness = (move |users: MockUserRepository,
                             playlists: MockMusicPlaylistRepository|
              -> GalleryFactoryHarness {
            let unit_of_work = TestUnitOfWork {
                music_playlists: playlists,
                users,
                ..TestUnitOfWork::default()
            };
            GalleryFactoryHarness::new(unit_of_work)
        })(users, playlists);
        let use_case: UseCase = GetPlaylistTrack::new(Arc::clone(&harness.factory));

        // Act
        let result = use_case
            .execute(GetPlaylistTrackCommand::new(1, 999, 0))
            .await;

        // Assert
        assert!(matches!(result, Err(GetPlaylistTrackError::NoSuchPlaylist)));
        Ok(())
    }

    #[tokio::test]
    async fn get_playlist_track_unknown_caller_returns_no_such_caller() -> Result<(), Box<dyn Error>>
    {
        // Arrange
        let mut users = MockUserRepository::new();
        users
            .expect_search()
            .times(1)
            .returning(|_| Box::pin(async { Ok(Vec::new()) }));
        let harness = (move |users: MockUserRepository,
                             playlists: MockMusicPlaylistRepository|
              -> GalleryFactoryHarness {
            let unit_of_work = TestUnitOfWork {
                music_playlists: playlists,
                users,
                ..TestUnitOfWork::default()
            };
            GalleryFactoryHarness::new(unit_of_work)
        })(users, MockMusicPlaylistRepository::new());
        let use_case: UseCase = GetPlaylistTrack::new(Arc::clone(&harness.factory));

        // Act
        let result = use_case
            .execute(GetPlaylistTrackCommand::new(999, 1, 0))
            .await;

        // Assert
        assert!(matches!(result, Err(GetPlaylistTrackError::NoSuchCaller)));
        Ok(())
    }

    #[tokio::test]
    async fn get_playlist_track_repository_failure_returns_unknown() -> Result<(), Box<dyn Error>> {
        // Arrange
        let mut users = MockUserRepository::new();
        (move |users: &mut MockUserRepository,
               caller_id: i64,
               role: Role|
              -> Result<(), Box<dyn Error>> {
            let caller = User::try_new(caller_id, "caller".to_owned(), None, caller_id, role)?;
            users
                .expect_search()
                .times(1)
                .withf(move |filter| filter.id == Some(caller_id))
                .return_once(move |_| Box::pin(async move { Ok(vec![caller]) }));
            Ok(())
        })(&mut users, 1, Role::Standard)?;
        let mut playlists = MockMusicPlaylistRepository::new();
        playlists
            .expect_search()
            .times(1)
            .returning(|_| Box::pin(async { Err(RepositoryError::OperationFailed) }));
        let harness = (move |users: MockUserRepository,
                             playlists: MockMusicPlaylistRepository|
              -> GalleryFactoryHarness {
            let unit_of_work = TestUnitOfWork {
                music_playlists: playlists,
                users,
                ..TestUnitOfWork::default()
            };
            GalleryFactoryHarness::new(unit_of_work)
        })(users, playlists);
        let use_case: UseCase = GetPlaylistTrack::new(Arc::clone(&harness.factory));

        // Act
        let result = use_case
            .execute(GetPlaylistTrackCommand::new(1, 2, 0))
            .await;

        // Assert
        assert!(matches!(result, Err(GetPlaylistTrackError::Unknown(_))));
        Ok(())
    }
}
