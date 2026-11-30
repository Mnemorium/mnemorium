//! The `GetPlaylist` use case.

use crate::application::authorization::authorize;
use crate::application::readable_view;
use crate::domain::model::{ResourceKind, ResourceRef};
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use crate::application::port::{
    GetPlaylistCommand, GetPlaylistError, GetPlaylistResponse, GetPlaylistUseCase,
};
use crate::domain::model::Action;
use crate::domain::port::{
    IdentityUnitOfWork, LibraryUnitOfWork, MusicPlaylistFilter, MusicPlaylistRepository as _,
    UnitOfWork as _, UnitOfWorkFactory, UserFilter, UserRepository as _, UserUnitOfWork,
};

pub(crate) struct GetPlaylist<F> {
    unit_of_work_factory: Arc<F>,
}

impl<F: UnitOfWorkFactory> GetPlaylist<F> {
    #[must_use]
    pub(crate) fn new(unit_of_work_factory: Arc<F>) -> Self {
        Self {
            unit_of_work_factory,
        }
    }
}

impl<F> GetPlaylistUseCase for GetPlaylist<F>
where
    F: UnitOfWorkFactory,
    F::Uow: IdentityUnitOfWork + LibraryUnitOfWork + UserUnitOfWork,
{
    fn execute<'future>(
        &'future self,
        command: GetPlaylistCommand,
    ) -> Pin<Box<dyn Future<Output = Result<GetPlaylistResponse, GetPlaylistError>> + Send + 'future>>
    {
        let unit_of_work_factory = Arc::clone(&self.unit_of_work_factory);

        Box::pin(async move {
            let mut unit_of_work = unit_of_work_factory
                .begin()
                .await
                .map_err(|error| GetPlaylistError::Unknown(error.into()))?;

            let result = async {
                let caller = unit_of_work
                    .users()
                    .search(&UserFilter {
                        id: Some(command.caller_id()),
                        ..UserFilter::default()
                    })
                    .await
                    .map_err(|error| GetPlaylistError::Unknown(error.into()))?
                    .into_iter()
                    .next()
                    .ok_or(GetPlaylistError::NoSuchCaller)?;

                let playlist = unit_of_work
                    .music_playlists()
                    .search(&MusicPlaylistFilter {
                        id: Some(command.playlist_id()),
                        ..MusicPlaylistFilter::default()
                    })
                    .await
                    .map_err(|error| GetPlaylistError::Unknown(error.into()))?
                    .into_iter()
                    .next()
                    .ok_or(GetPlaylistError::NoSuchPlaylist)?;

                authorize(
                    &mut unit_of_work.resources(),
                    &caller,
                    ResourceRef::new(ResourceKind::MusicPlaylist, playlist.id()),
                    Action::View,
                    None,
                )
                .await
                .map_err(|_| GetPlaylistError::NoSuchPlaylist)?;

                let visible = readable_view(&mut unit_of_work, &caller, playlist)
                    .await
                    .map_err(|error| GetPlaylistError::Unknown(anyhow::Error::new(error)))?;

                Ok(GetPlaylistResponse::new(visible))
            }
            .await;

            match result {
                Ok(value) => {
                    unit_of_work
                        .commit()
                        .await
                        .map_err(|error| GetPlaylistError::Unknown(error.into()))?;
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

    type UseCase = GetPlaylist<TestFactory>;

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
        name: &str,
        is_public: bool,
        tracks: Vec<MusicRecording>,
    ) -> MusicPlaylist {
        MusicPlaylist::new(
            id,
            name.to_owned(),
            NaiveDateTime::default(),
            NaiveDateTime::default(),
            user_id,
            is_public,
            None,
            tracks,
        )
    }

    #[tokio::test]
    async fn get_playlist_owner_reads_private_playlist_with_tracks() -> Result<(), Box<dyn Error>> {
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
            playlist(3, 4, "Mine", false, vec![track(30, 0)?]),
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
        let use_case: UseCase = GetPlaylist::new(Arc::clone(&harness.factory));

        // Act
        let response = use_case.execute(GetPlaylistCommand::new(4, 3)).await?;

        // Assert
        assert_eq!(response.playlist().id(), 3);
        assert_eq!(response.playlist().tracks().len(), 1);
        assert_eq!(
            response
                .playlist()
                .tracks()
                .first()
                .and_then(|track| track.index().playlist_index()),
            Some(0)
        );
        assert!(harness.committed.load(Ordering::SeqCst));
        Ok(())
    }

    // proves: SCN-MUSIC-021-D — Business rule
    #[tokio::test]
    async fn get_playlist_omits_a_recording_the_caller_may_not_read() -> Result<(), Box<dyn Error>>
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
        })(
            &mut playlists,
            playlist(3, 4, "Mine", false, vec![track(30, 0)?, track(31, 2)?]),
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
        let use_case: UseCase = GetPlaylist::new(Arc::clone(&harness.factory));

        // Act
        let response = use_case.execute(GetPlaylistCommand::new(4, 3)).await?;

        // Assert: the unreadable recording is absent and the survivor is re-indexed.
        assert_eq!(response.playlist().tracks().len(), 1);
        assert_eq!(
            response.playlist().tracks().first().map(MusicRecording::id),
            Some(30)
        );
        assert_eq!(
            response
                .playlist()
                .tracks()
                .first()
                .and_then(|track| track.index().playlist_index()),
            Some(0)
        );
        Ok(())
    }

    #[tokio::test]
    async fn get_playlist_any_caller_reads_a_public_playlist() -> Result<(), Box<dyn Error>> {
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
        })(&mut users, 9, Role::Standard)?;
        let mut playlists = MockMusicPlaylistRepository::new();
        (move |playlists: &mut MockMusicPlaylistRepository, playlist: MusicPlaylist| {
            let playlist_id = playlist.id();
            playlists
                .expect_search()
                .times(1)
                .withf(move |filter| filter.id == Some(playlist_id))
                .return_once(move |_| Box::pin(async move { Ok(vec![playlist]) }));
        })(&mut playlists, playlist(2, 3, "Public", true, Vec::new()));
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
        let use_case: UseCase = GetPlaylist::new(Arc::clone(&harness.factory));

        // Act
        let response = use_case.execute(GetPlaylistCommand::new(9, 2)).await?;

        // Assert
        assert_eq!(response.playlist().id(), 2);
        Ok(())
    }

    #[tokio::test]
    async fn get_playlist_root_admin_reads_a_private_playlist() -> Result<(), Box<dyn Error>> {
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
        })(&mut users, 0, Role::Admin)?;
        let mut playlists = MockMusicPlaylistRepository::new();
        (move |playlists: &mut MockMusicPlaylistRepository, playlist: MusicPlaylist| {
            let playlist_id = playlist.id();
            playlists
                .expect_search()
                .times(1)
                .withf(move |filter| filter.id == Some(playlist_id))
                .return_once(move |_| Box::pin(async move { Ok(vec![playlist]) }));
        })(&mut playlists, playlist(3, 4, "Mine", false, Vec::new()));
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
        let use_case: UseCase = GetPlaylist::new(Arc::clone(&harness.factory));

        // Act
        let response = use_case.execute(GetPlaylistCommand::new(0, 3)).await?;

        // Assert
        assert_eq!(response.playlist().id(), 3);
        Ok(())
    }

    #[tokio::test]
    async fn get_playlist_carries_the_cover_of_a_playlist_with_artwork()
    -> Result<(), Box<dyn Error>> {
        // Arrange: a playlist whose artwork is file 19.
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
        let covered = MusicPlaylist::new(
            3,
            "Mine".to_owned(),
            NaiveDateTime::default(),
            NaiveDateTime::default(),
            4,
            false,
            Some(19),
            Vec::new(),
        );
        assert_eq!(
            covered.cover_image_id(),
            Some(19),
            "a playlist built with artwork must report the identifier"
        );
        let mut playlists = MockMusicPlaylistRepository::new();
        (move |playlists: &mut MockMusicPlaylistRepository, playlist: MusicPlaylist| {
            let playlist_id = playlist.id();
            playlists
                .expect_search()
                .times(1)
                .withf(move |filter| filter.id == Some(playlist_id))
                .return_once(move |_| Box::pin(async move { Ok(vec![playlist]) }));
        })(&mut playlists, covered);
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
        let use_case: UseCase = GetPlaylist::new(Arc::clone(&harness.factory));

        // Act
        let response = use_case.execute(GetPlaylistCommand::new(4, 3)).await?;

        // Assert
        assert_eq!(response.playlist().cover_image_id(), Some(19));
        Ok(())
    }
    #[tokio::test]
    async fn get_playlist_unknown_playlist_returns_no_such_playlist() -> Result<(), Box<dyn Error>>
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
        let use_case: UseCase = GetPlaylist::new(Arc::clone(&harness.factory));

        // Act
        let result = use_case.execute(GetPlaylistCommand::new(1, 999)).await;

        // Assert
        assert!(matches!(result, Err(GetPlaylistError::NoSuchPlaylist)));
        Ok(())
    }

    #[tokio::test]
    async fn get_playlist_unknown_caller_returns_no_such_caller() -> Result<(), Box<dyn Error>> {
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
        let use_case: UseCase = GetPlaylist::new(Arc::clone(&harness.factory));

        // Act
        let result = use_case.execute(GetPlaylistCommand::new(999, 1)).await;

        // Assert
        assert!(matches!(result, Err(GetPlaylistError::NoSuchCaller)));
        Ok(())
    }

    #[tokio::test]
    async fn get_playlist_repository_failure_returns_unknown() -> Result<(), Box<dyn Error>> {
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
        let use_case: UseCase = GetPlaylist::new(Arc::clone(&harness.factory));

        // Act
        let result = use_case.execute(GetPlaylistCommand::new(1, 2)).await;

        // Assert
        assert!(matches!(result, Err(GetPlaylistError::Unknown(_))));
        assert!(harness.rolled_back.load(Ordering::SeqCst));
        Ok(())
    }
}
