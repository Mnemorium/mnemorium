//! The `PutAlbumTrack` use case.

use crate::application::authorization::authorize;
use crate::application::{
    HolderError, OwnerScope, adopt_asset, ensure_resource, prune_playlists_for,
};
use crate::domain::model::{ChildKind, ResourceKind, ResourceRef, Visibility};
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use crate::application::port::{
    PutAlbumTrackCommand, PutAlbumTrackError, PutAlbumTrackResponse, PutAlbumTrackUseCase,
};
use crate::domain::model::{Action, MusicMedium, MusicRecording, TrackIndex};
use crate::domain::port::{
    IdentityUnitOfWork, LibraryUnitOfWork, MusicAlbumFilter, MusicAlbumRepository as _,
    MusicPlaylistFilter, MusicPlaylistRepository as _, MusicRecordingFilter, RepositoryError,
    ResourceRepository as _, UnitOfWork as _, UnitOfWorkFactory, UserFilter, UserRepository as _,
    UserUnitOfWork,
};

pub(crate) struct PutAlbumTrack<F> {
    unit_of_work_factory: Arc<F>,
}

impl<F: UnitOfWorkFactory> PutAlbumTrack<F> {
    #[must_use]
    pub(crate) fn new(unit_of_work_factory: Arc<F>) -> Self {
        Self {
            unit_of_work_factory,
        }
    }
}

impl<F> PutAlbumTrackUseCase for PutAlbumTrack<F>
where
    F: UnitOfWorkFactory,
    F::Uow: IdentityUnitOfWork + LibraryUnitOfWork + UserUnitOfWork,
{
    fn execute<'future>(
        &'future self,
        command: PutAlbumTrackCommand,
    ) -> Pin<
        Box<
            dyn Future<Output = Result<PutAlbumTrackResponse, PutAlbumTrackError>> + Send + 'future,
        >,
    > {
        let unit_of_work_factory = Arc::clone(&self.unit_of_work_factory);

        Box::pin(async move {
            let mut unit_of_work = unit_of_work_factory
                .begin_write()
                .await
                .map_err(|error| PutAlbumTrackError::Unknown(error.into()))?;

            let result = async {
                let caller = unit_of_work
                    .users()
                    .search(&UserFilter {
                        id: Some(command.caller_id()),
                        ..UserFilter::default()
                    })
                    .await
                    .map_err(|error| PutAlbumTrackError::Unknown(error.into()))?
                    .into_iter()
                    .next()
                    .ok_or(PutAlbumTrackError::NoSuchCaller)?;

                let album = unit_of_work
                    .music_albums()
                    .search(&MusicAlbumFilter {
                        id: Some(command.album_id()),
                        ..MusicAlbumFilter::default()
                    })
                    .await
                    .map_err(|error| PutAlbumTrackError::Unknown(error.into()))?
                    .into_iter()
                    .next()
                    .ok_or(PutAlbumTrackError::NoSuchAlbum)?;

                authorize(
                    &mut unit_of_work.resources(),
                    &caller,
                    ResourceRef::new(ResourceKind::MusicAlbum, album.id()),
                    Action::View,
                    None,
                )
                .await
                .map_err(|_| PutAlbumTrackError::NoSuchAlbum)?;
                authorize(
                    &mut unit_of_work.resources(),
                    &caller,
                    ResourceRef::new(ResourceKind::MusicAlbum, album.id()),
                    Action::CreateChild,
                    Some(ChildKind::MusicRecording),
                )
                .await
                .map_err(|error| {
                    if error.conceals() {
                        PutAlbumTrackError::NoSuchAlbum
                    } else {
                        PutAlbumTrackError::Forbidden
                    }
                })?;

                if album.id() == 0 {
                    return Err(PutAlbumTrackError::DefaultAlbum);
                }
                let medium = album
                    .mediums()
                    .iter()
                    .find(|medium| medium.index().index() == command.medium_index())
                    .ok_or(PutAlbumTrackError::NoSuchMedium)?;
                let destination = medium
                    .tracks()
                    .iter()
                    .find(|track| track.index().medium_index() == Some(command.track_index()));
                if destination.is_some_and(|track| track.id() != command.recording_id()) {
                    return Err(PutAlbumTrackError::Conflict);
                }
                let recorded = unit_of_work
                    .music_albums()
                    .search_recordings(&MusicRecordingFilter {
                        id: Some(command.recording_id()),
                        ..MusicRecordingFilter::default()
                    })
                    .await
                    .map_err(|error| PutAlbumTrackError::Unknown(error.into()))?
                    .into_iter()
                    .next()
                    .ok_or(PutAlbumTrackError::NoSuchRecording)?;
                let created = destination.is_none() && recorded.index().medium_index().is_none();

                let mut tracks: Vec<MusicRecording> = medium
                    .tracks()
                    .iter()
                    .filter(|track| {
                        track.index().medium_index() != Some(command.track_index())
                            && track.id() != command.recording_id()
                    })
                    .cloned()
                    .collect();
                tracks.push(
                    MusicRecording::try_new(
                        recorded.id(),
                        recorded.name().map(str::to_owned),
                        recorded.isrc_code().map(str::to_owned),
                        recorded.audio_id(),
                        recorded.file_id(),
                        recorded.music_group_ids().map(<[_]>::to_vec),
                        TrackIndex::MediumIndex(command.track_index()),
                    )
                    .map_err(|_| PutAlbumTrackError::NoSuchRecording)?,
                );

                unit_of_work
                    .music_albums()
                    .save_medium(album.id(), MusicMedium::new(medium.index(), tracks))
                    .await
                    .map_err(|error| {
                        if matches!(
                            error,
                            RepositoryError::Conflict | RepositoryError::AlreadyExist
                        ) {
                            PutAlbumTrackError::Conflict
                        } else {
                            PutAlbumTrackError::Unknown(error.into())
                        }
                    })?
                    .ok_or(PutAlbumTrackError::NoSuchMedium)?;

                let medium_id = unit_of_work
                    .music_albums()
                    .medium_id(album.id(), command.medium_index())
                    .await
                    .map_err(|error| PutAlbumTrackError::Unknown(error.into()))?
                    .ok_or(PutAlbumTrackError::NoSuchMedium)?;

                ensure_resource(
                    &mut unit_of_work,
                    ResourceRef::new(ResourceKind::MusicAlbum, album.id()),
                    ResourceRef::new(ResourceKind::Catalogue, 0),
                    Visibility::Public,
                )
                .await
                .map_err(|error| match error {
                    HolderError::Conflict => PutAlbumTrackError::Conflict,
                    HolderError::Unknown(source) => PutAlbumTrackError::Unknown(source),
                })?;
                let medium_resource_id = ensure_resource(
                    &mut unit_of_work,
                    ResourceRef::new(ResourceKind::MusicMedium, medium_id),
                    ResourceRef::new(ResourceKind::MusicAlbum, album.id()),
                    Visibility::Public,
                )
                .await
                .map_err(|error| match error {
                    HolderError::Conflict => PutAlbumTrackError::Conflict,
                    HolderError::Unknown(source) => PutAlbumTrackError::Unknown(source),
                })?;
                let recording_address =
                    ResourceRef::new(ResourceKind::MusicRecording, command.recording_id());
                let recording_resource_id = ensure_resource(
                    &mut unit_of_work,
                    recording_address,
                    ResourceRef::new(ResourceKind::MusicMedium, medium_id),
                    Visibility::Public,
                )
                .await
                .map_err(|error| match error {
                    HolderError::Conflict => PutAlbumTrackError::Conflict,
                    HolderError::Unknown(source) => PutAlbumTrackError::Unknown(source),
                })?;
                unit_of_work
                    .resources()
                    .reassign_owner(recording_address, None, Some(medium_resource_id))
                    .await
                    .map_err(|error| PutAlbumTrackError::Unknown(error.into()))?;
                let audio_address = ResourceRef::new(ResourceKind::Audio, recorded.audio_id());
                let audio_is_free = unit_of_work
                    .resources()
                    .find(audio_address)
                    .await
                    .map_err(|error| PutAlbumTrackError::Unknown(error.into()))?
                    .is_none_or(|resource| resource.auth_parent_id().is_none());
                if audio_is_free {
                    adopt_asset(
                        &mut unit_of_work,
                        audio_address,
                        recorded.file_id(),
                        recording_resource_id,
                        Some(0),
                    )
                    .await
                    .map_err(|error| match error {
                        HolderError::Conflict => PutAlbumTrackError::Conflict,
                        HolderError::Unknown(source) => PutAlbumTrackError::Unknown(source),
                    })?;
                }

                let owners = unit_of_work
                    .music_playlists()
                    .search(&MusicPlaylistFilter {
                        recording_id: Some(command.recording_id()),
                        ..MusicPlaylistFilter::default()
                    })
                    .await
                    .map_err(|error| PutAlbumTrackError::Unknown(error.into()))?
                    .into_iter()
                    .map(|playlist| playlist.user_id())
                    .collect::<Vec<_>>();
                prune_playlists_for(&mut unit_of_work, OwnerScope::Users(owners))
                    .await
                    .map_err(|error| PutAlbumTrackError::Unknown(anyhow::Error::new(error)))?;

                let stored = unit_of_work
                    .music_albums()
                    .search(&MusicAlbumFilter {
                        id: Some(album.id()),
                        ..MusicAlbumFilter::default()
                    })
                    .await
                    .map_err(|error| PutAlbumTrackError::Unknown(error.into()))?
                    .into_iter()
                    .next()
                    .ok_or(PutAlbumTrackError::NoSuchAlbum)?;

                Ok(PutAlbumTrackResponse::new(
                    stored,
                    command.medium_index(),
                    command.track_index(),
                    created,
                ))
            }
            .await;

            match result {
                Ok(value) => {
                    unit_of_work
                        .commit()
                        .await
                        .map_err(|error| PutAlbumTrackError::Unknown(error.into()))?;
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
    use crate::domain::NumericID;

    use crate::domain::model::{
        MediumIndex, MusicAlbum, MusicMedium, MusicRecording, Role, TrackIndex, User,
    };

    use crate::domain::port::{
        MockMusicAlbumRepository, MockMusicPlaylistRepository, MockUserRepository,
    };

    use crate::test_helpers::*;
    use std::error::Error;
    use std::sync::atomic::Ordering;

    type UseCase = PutAlbumTrack<TestFactory>;

    fn album_with_medium(id: NumericID) -> Result<MusicAlbum, Box<dyn Error>> {
        sample_album(id, vec![MusicMedium::new(MediumIndex::Cd(1), Vec::new())])
    }

    fn recording_at(index: TrackIndex) -> Result<MusicRecording, Box<dyn Error>> {
        Ok(MusicRecording::try_new(
            5,
            Some("So What".to_owned()),
            None,
            1,
            2,
            None,
            index,
        )?)
    }

    fn recording(index: u8) -> Result<MusicRecording, Box<dyn Error>> {
        recording_at(TrackIndex::MediumIndex(index))
    }

    fn album_with_recording(
        id: NumericID,
        recording_id: NumericID,
        track_index: u8,
    ) -> Result<MusicAlbum, Box<dyn Error>> {
        let placed = MusicRecording::try_new(
            recording_id,
            Some("So What".to_owned()),
            None,
            1,
            2,
            None,
            TrackIndex::MediumIndex(track_index),
        )?;
        sample_album(id, vec![MusicMedium::new(MediumIndex::Cd(1), vec![placed])])
    }

    #[tokio::test]
    async fn put_album_track_places_a_recording() -> Result<(), Box<dyn Error>> {
        // Arrange
        let mut users = MockUserRepository::new();
        (move |users: &mut MockUserRepository,
               caller_id: NumericID|
              -> Result<(), Box<dyn Error>> {
            let caller =
                User::try_new(caller_id, "admin".to_owned(), None, caller_id, Role::Admin)?;
            users
                .expect_search()
                .times(1)
                .withf(move |filter| filter.id == Some(caller_id))
                .return_once(move |_| Box::pin(async move { Ok(vec![caller]) }));
            Ok(())
        })(&mut users, 1)?;
        let mut albums = MockMusicAlbumRepository::new();
        (move |albums: &mut MockMusicAlbumRepository, album: MusicAlbum| {
            let album_id = album.id();
            albums
                .expect_search()
                .times(1)
                .withf(move |filter| filter.id == Some(album_id))
                .return_once(move |_| {
                    let found = album.clone();
                    Box::pin(async move { Ok(vec![found]) })
                });
        })(&mut albums, album_with_medium(7)?);
        let placed = recording_at(TrackIndex::Unplaced)?;
        (move |albums: &mut MockMusicAlbumRepository, recorded: MusicRecording| {
            let recording_id = recorded.id();
            albums
                .expect_search_recordings()
                .times(1)
                .withf(move |filter| filter.id == Some(recording_id))
                .return_once(move |_| {
                    let found = recorded.clone();
                    Box::pin(async move { Ok(vec![found]) })
                });
        })(&mut albums, placed);
        albums
            .expect_save_medium()
            .times(1)
            .withf(|album_id, medium| {
                *album_id == 7
                    && medium.index() == MediumIndex::Cd(1)
                    && medium.tracks().len() == 1
                    && medium.tracks().first().is_some_and(|track| {
                        track.id() == 5 && track.index().medium_index() == Some(1)
                    })
            })
            .return_once(|_, medium| Box::pin(async move { Ok(Some(medium)) }));
        albums
            .expect_medium_id()
            .times(1)
            .returning(|_, _| Box::pin(async { Ok(Some(1)) }));
        (move |albums: &mut MockMusicAlbumRepository, album: MusicAlbum| {
            albums.expect_search().times(1).return_once(move |_| {
                let found = album.clone();
                Box::pin(async move { Ok(vec![found]) })
            });
        })(&mut albums, album_with_medium(7)?);
        let harness = (move |users: MockUserRepository,
                             albums: MockMusicAlbumRepository|
              -> GalleryFactoryHarness {
            let unit_of_work = TestUnitOfWork {
                music_albums: albums,
                music_playlists: {
                    let mut playlists = MockMusicPlaylistRepository::new();
                    playlists
                        .expect_search()
                        .returning(|_| Box::pin(async { Ok(Vec::new()) }));
                    playlists
                        .expect_save()
                        .returning(|playlist| Box::pin(async move { Ok(playlist) }));
                    playlists
                },
                users,
                ..TestUnitOfWork::default()
            };
            GalleryFactoryHarness::new(unit_of_work)
        })(users, albums);
        let use_case: UseCase = PutAlbumTrack::new(Arc::clone(&harness.factory));

        // Act
        let response = use_case
            .execute(PutAlbumTrackCommand::new(1, 7, 1, 1, 5))
            .await?;

        // Assert
        assert!(response.created());
        assert_eq!(response.track_index(), 1);
        assert!(harness.committed.load(Ordering::SeqCst));
        Ok(())
    }

    #[tokio::test]
    async fn put_album_track_moves_a_recording() -> Result<(), Box<dyn Error>> {
        // Arrange
        let mut users = MockUserRepository::new();
        (move |users: &mut MockUserRepository,
               caller_id: NumericID|
              -> Result<(), Box<dyn Error>> {
            let caller =
                User::try_new(caller_id, "admin".to_owned(), None, caller_id, Role::Admin)?;
            users
                .expect_search()
                .times(1)
                .withf(move |filter| filter.id == Some(caller_id))
                .return_once(move |_| Box::pin(async move { Ok(vec![caller]) }));
            Ok(())
        })(&mut users, 1)?;
        let mut albums = MockMusicAlbumRepository::new();
        (move |albums: &mut MockMusicAlbumRepository, album: MusicAlbum| {
            let album_id = album.id();
            albums
                .expect_search()
                .times(1)
                .withf(move |filter| filter.id == Some(album_id))
                .return_once(move |_| {
                    let found = album.clone();
                    Box::pin(async move { Ok(vec![found]) })
                });
        })(&mut albums, album_with_medium(7)?);
        (move |albums: &mut MockMusicAlbumRepository, recorded: MusicRecording| {
            let recording_id = recorded.id();
            albums
                .expect_search_recordings()
                .times(1)
                .withf(move |filter| filter.id == Some(recording_id))
                .return_once(move |_| {
                    let found = recorded.clone();
                    Box::pin(async move { Ok(vec![found]) })
                });
        })(&mut albums, recording(2)?);
        albums
            .expect_save_medium()
            .times(1)
            .return_once(|_, medium| Box::pin(async move { Ok(Some(medium)) }));
        albums
            .expect_medium_id()
            .times(1)
            .returning(|_, _| Box::pin(async { Ok(Some(1)) }));
        (move |albums: &mut MockMusicAlbumRepository, album: MusicAlbum| {
            albums.expect_search().times(1).return_once(move |_| {
                let found = album.clone();
                Box::pin(async move { Ok(vec![found]) })
            });
        })(&mut albums, album_with_medium(7)?);
        let harness = (move |users: MockUserRepository,
                             albums: MockMusicAlbumRepository|
              -> GalleryFactoryHarness {
            let unit_of_work = TestUnitOfWork {
                music_albums: albums,
                music_playlists: {
                    let mut playlists = MockMusicPlaylistRepository::new();
                    playlists
                        .expect_search()
                        .returning(|_| Box::pin(async { Ok(Vec::new()) }));
                    playlists
                        .expect_save()
                        .returning(|playlist| Box::pin(async move { Ok(playlist) }));
                    playlists
                },
                users,
                ..TestUnitOfWork::default()
            };
            GalleryFactoryHarness::new(unit_of_work)
        })(users, albums);
        let use_case: UseCase = PutAlbumTrack::new(Arc::clone(&harness.factory));

        // Act
        let response = use_case
            .execute(PutAlbumTrackCommand::new(1, 7, 1, 2, 5))
            .await?;

        // Assert
        assert!(!response.created());
        Ok(())
    }

    #[tokio::test]
    async fn put_album_track_same_address_is_unchanged() -> Result<(), Box<dyn Error>> {
        // Arrange
        let mut users = MockUserRepository::new();
        (move |users: &mut MockUserRepository,
               caller_id: NumericID|
              -> Result<(), Box<dyn Error>> {
            let caller =
                User::try_new(caller_id, "admin".to_owned(), None, caller_id, Role::Admin)?;
            users
                .expect_search()
                .times(1)
                .withf(move |filter| filter.id == Some(caller_id))
                .return_once(move |_| Box::pin(async move { Ok(vec![caller]) }));
            Ok(())
        })(&mut users, 1)?;
        let mut albums = MockMusicAlbumRepository::new();
        (move |albums: &mut MockMusicAlbumRepository, album: MusicAlbum| {
            let album_id = album.id();
            albums
                .expect_search()
                .times(1)
                .withf(move |filter| filter.id == Some(album_id))
                .return_once(move |_| {
                    let found = album.clone();
                    Box::pin(async move { Ok(vec![found]) })
                });
        })(&mut albums, album_with_recording(7, 5, 1)?);
        (move |albums: &mut MockMusicAlbumRepository, recorded: MusicRecording| {
            let recording_id = recorded.id();
            albums
                .expect_search_recordings()
                .times(1)
                .withf(move |filter| filter.id == Some(recording_id))
                .return_once(move |_| {
                    let found = recorded.clone();
                    Box::pin(async move { Ok(vec![found]) })
                });
        })(&mut albums, recording(1)?);
        albums
            .expect_save_medium()
            .times(1)
            .return_once(|_, medium| Box::pin(async move { Ok(Some(medium)) }));
        albums
            .expect_medium_id()
            .times(1)
            .returning(|_, _| Box::pin(async { Ok(Some(1)) }));
        (move |albums: &mut MockMusicAlbumRepository, album: MusicAlbum| {
            albums.expect_search().times(1).return_once(move |_| {
                let found = album.clone();
                Box::pin(async move { Ok(vec![found]) })
            });
        })(&mut albums, album_with_medium(7)?);
        let harness = (move |users: MockUserRepository,
                             albums: MockMusicAlbumRepository|
              -> GalleryFactoryHarness {
            let unit_of_work = TestUnitOfWork {
                music_albums: albums,
                music_playlists: {
                    let mut playlists = MockMusicPlaylistRepository::new();
                    playlists
                        .expect_search()
                        .returning(|_| Box::pin(async { Ok(Vec::new()) }));
                    playlists
                        .expect_save()
                        .returning(|playlist| Box::pin(async move { Ok(playlist) }));
                    playlists
                },
                users,
                ..TestUnitOfWork::default()
            };
            GalleryFactoryHarness::new(unit_of_work)
        })(users, albums);
        let use_case: UseCase = PutAlbumTrack::new(Arc::clone(&harness.factory));

        // Act
        let response = use_case
            .execute(PutAlbumTrackCommand::new(1, 7, 1, 1, 5))
            .await?;

        // Assert
        assert!(!response.created());
        Ok(())
    }

    #[tokio::test]
    async fn put_album_track_occupied_destination_is_conflict() -> Result<(), Box<dyn Error>> {
        // Arrange
        let mut users = MockUserRepository::new();
        (move |users: &mut MockUserRepository,
               caller_id: NumericID|
              -> Result<(), Box<dyn Error>> {
            let caller =
                User::try_new(caller_id, "admin".to_owned(), None, caller_id, Role::Admin)?;
            users
                .expect_search()
                .times(1)
                .withf(move |filter| filter.id == Some(caller_id))
                .return_once(move |_| Box::pin(async move { Ok(vec![caller]) }));
            Ok(())
        })(&mut users, 1)?;
        let mut albums = MockMusicAlbumRepository::new();
        (move |albums: &mut MockMusicAlbumRepository, album: MusicAlbum| {
            let album_id = album.id();
            albums
                .expect_search()
                .times(1)
                .withf(move |filter| filter.id == Some(album_id))
                .return_once(move |_| {
                    let found = album.clone();
                    Box::pin(async move { Ok(vec![found]) })
                });
        })(&mut albums, album_with_recording(7, 6, 1)?);
        albums.expect_save_medium().times(0);
        let harness = (move |users: MockUserRepository,
                             albums: MockMusicAlbumRepository|
              -> GalleryFactoryHarness {
            let unit_of_work = TestUnitOfWork {
                music_albums: albums,
                music_playlists: {
                    let mut playlists = MockMusicPlaylistRepository::new();
                    playlists
                        .expect_search()
                        .returning(|_| Box::pin(async { Ok(Vec::new()) }));
                    playlists
                        .expect_save()
                        .returning(|playlist| Box::pin(async move { Ok(playlist) }));
                    playlists
                },
                users,
                ..TestUnitOfWork::default()
            };
            GalleryFactoryHarness::new(unit_of_work)
        })(users, albums);
        let use_case: UseCase = PutAlbumTrack::new(Arc::clone(&harness.factory));

        // Act
        let result = use_case
            .execute(PutAlbumTrackCommand::new(1, 7, 1, 1, 5))
            .await;

        // Assert
        assert!(matches!(result, Err(PutAlbumTrackError::Conflict)));
        assert!(harness.rolled_back.load(Ordering::SeqCst));
        Ok(())
    }

    #[tokio::test]
    async fn put_album_track_unknown_recording_is_unprocessable() -> Result<(), Box<dyn Error>> {
        // Arrange
        let mut users = MockUserRepository::new();
        (move |users: &mut MockUserRepository,
               caller_id: NumericID|
              -> Result<(), Box<dyn Error>> {
            let caller =
                User::try_new(caller_id, "admin".to_owned(), None, caller_id, Role::Admin)?;
            users
                .expect_search()
                .times(1)
                .withf(move |filter| filter.id == Some(caller_id))
                .return_once(move |_| Box::pin(async move { Ok(vec![caller]) }));
            Ok(())
        })(&mut users, 1)?;
        let mut albums = MockMusicAlbumRepository::new();
        (move |albums: &mut MockMusicAlbumRepository, album: MusicAlbum| {
            let album_id = album.id();
            albums
                .expect_search()
                .times(1)
                .withf(move |filter| filter.id == Some(album_id))
                .return_once(move |_| {
                    let found = album.clone();
                    Box::pin(async move { Ok(vec![found]) })
                });
        })(&mut albums, album_with_medium(7)?);
        albums
            .expect_search_recordings()
            .times(1)
            .returning(|_| Box::pin(async { Ok(Vec::new()) }));
        albums.expect_save_medium().times(0);
        let harness = (move |users: MockUserRepository,
                             albums: MockMusicAlbumRepository|
              -> GalleryFactoryHarness {
            let unit_of_work = TestUnitOfWork {
                music_albums: albums,
                music_playlists: {
                    let mut playlists = MockMusicPlaylistRepository::new();
                    playlists
                        .expect_search()
                        .returning(|_| Box::pin(async { Ok(Vec::new()) }));
                    playlists
                        .expect_save()
                        .returning(|playlist| Box::pin(async move { Ok(playlist) }));
                    playlists
                },
                users,
                ..TestUnitOfWork::default()
            };
            GalleryFactoryHarness::new(unit_of_work)
        })(users, albums);
        let use_case: UseCase = PutAlbumTrack::new(Arc::clone(&harness.factory));

        // Act
        let result = use_case
            .execute(PutAlbumTrackCommand::new(1, 7, 1, 1, 404))
            .await;

        // Assert
        assert!(matches!(result, Err(PutAlbumTrackError::NoSuchRecording)));
        Ok(())
    }

    #[tokio::test]
    async fn put_album_track_unknown_medium_is_not_found() -> Result<(), Box<dyn Error>> {
        // Arrange
        let mut users = MockUserRepository::new();
        (move |users: &mut MockUserRepository,
               caller_id: NumericID|
              -> Result<(), Box<dyn Error>> {
            let caller =
                User::try_new(caller_id, "admin".to_owned(), None, caller_id, Role::Admin)?;
            users
                .expect_search()
                .times(1)
                .withf(move |filter| filter.id == Some(caller_id))
                .return_once(move |_| Box::pin(async move { Ok(vec![caller]) }));
            Ok(())
        })(&mut users, 1)?;
        let mut albums = MockMusicAlbumRepository::new();
        (move |albums: &mut MockMusicAlbumRepository, album: MusicAlbum| {
            let album_id = album.id();
            albums
                .expect_search()
                .times(1)
                .withf(move |filter| filter.id == Some(album_id))
                .return_once(move |_| {
                    let found = album.clone();
                    Box::pin(async move { Ok(vec![found]) })
                });
        })(&mut albums, album_with_medium(7)?);
        let harness = (move |users: MockUserRepository,
                             albums: MockMusicAlbumRepository|
              -> GalleryFactoryHarness {
            let unit_of_work = TestUnitOfWork {
                music_albums: albums,
                music_playlists: {
                    let mut playlists = MockMusicPlaylistRepository::new();
                    playlists
                        .expect_search()
                        .returning(|_| Box::pin(async { Ok(Vec::new()) }));
                    playlists
                        .expect_save()
                        .returning(|playlist| Box::pin(async move { Ok(playlist) }));
                    playlists
                },
                users,
                ..TestUnitOfWork::default()
            };
            GalleryFactoryHarness::new(unit_of_work)
        })(users, albums);
        let use_case: UseCase = PutAlbumTrack::new(Arc::clone(&harness.factory));

        // Act
        let result = use_case
            .execute(PutAlbumTrackCommand::new(1, 7, 2, 1, 5))
            .await;

        // Assert
        assert!(matches!(result, Err(PutAlbumTrackError::NoSuchMedium)));
        Ok(())
    }

    #[tokio::test]
    async fn put_album_track_rejects_the_default_album() -> Result<(), Box<dyn Error>> {
        // Arrange
        let mut users = MockUserRepository::new();
        (move |users: &mut MockUserRepository,
               caller_id: NumericID|
              -> Result<(), Box<dyn Error>> {
            let caller =
                User::try_new(caller_id, "admin".to_owned(), None, caller_id, Role::Admin)?;
            users
                .expect_search()
                .times(1)
                .withf(move |filter| filter.id == Some(caller_id))
                .return_once(move |_| Box::pin(async move { Ok(vec![caller]) }));
            Ok(())
        })(&mut users, 1)?;
        let mut albums = MockMusicAlbumRepository::new();
        (move |albums: &mut MockMusicAlbumRepository, album: MusicAlbum| {
            let album_id = album.id();
            albums
                .expect_search()
                .times(1)
                .withf(move |filter| filter.id == Some(album_id))
                .return_once(move |_| {
                    let found = album.clone();
                    Box::pin(async move { Ok(vec![found]) })
                });
        })(&mut albums, album_with_medium(0)?);
        let harness = (move |users: MockUserRepository,
                             albums: MockMusicAlbumRepository|
              -> GalleryFactoryHarness {
            let unit_of_work = TestUnitOfWork {
                music_albums: albums,
                music_playlists: {
                    let mut playlists = MockMusicPlaylistRepository::new();
                    playlists
                        .expect_search()
                        .returning(|_| Box::pin(async { Ok(Vec::new()) }));
                    playlists
                        .expect_save()
                        .returning(|playlist| Box::pin(async move { Ok(playlist) }));
                    playlists
                },
                users,
                ..TestUnitOfWork::default()
            };
            GalleryFactoryHarness::new(unit_of_work)
        })(users, albums);
        let use_case: UseCase = PutAlbumTrack::new(Arc::clone(&harness.factory));

        // Act
        let result = use_case
            .execute(PutAlbumTrackCommand::new(1, 0, 1, 1, 5))
            .await;

        // Assert
        assert!(matches!(result, Err(PutAlbumTrackError::DefaultAlbum)));
        Ok(())
    }

    #[tokio::test]
    async fn put_album_track_dependency_failure_returns_unknown() -> Result<(), Box<dyn Error>> {
        // Arrange: the placement check fails at the port.
        let mut users = MockUserRepository::new();
        (move |users: &mut MockUserRepository,
               caller_id: NumericID|
              -> Result<(), Box<dyn Error>> {
            let caller =
                User::try_new(caller_id, "admin".to_owned(), None, caller_id, Role::Admin)?;
            users
                .expect_search()
                .times(1)
                .withf(move |filter| filter.id == Some(caller_id))
                .return_once(move |_| Box::pin(async move { Ok(vec![caller]) }));
            Ok(())
        })(&mut users, 1)?;
        let mut albums = MockMusicAlbumRepository::new();
        (move |albums: &mut MockMusicAlbumRepository, album: MusicAlbum| {
            let album_id = album.id();
            albums
                .expect_search()
                .times(1)
                .withf(move |filter| filter.id == Some(album_id))
                .return_once(move |_| {
                    let found = album.clone();
                    Box::pin(async move { Ok(vec![found]) })
                });
        })(&mut albums, album_with_medium(7)?);
        albums
            .expect_search_recordings()
            .times(1)
            .returning(|_| Box::pin(async { Err(RepositoryError::Unavailable) }));
        let harness = (move |users: MockUserRepository,
                             albums: MockMusicAlbumRepository|
              -> GalleryFactoryHarness {
            let unit_of_work = TestUnitOfWork {
                music_albums: albums,
                music_playlists: {
                    let mut playlists = MockMusicPlaylistRepository::new();
                    playlists
                        .expect_search()
                        .returning(|_| Box::pin(async { Ok(Vec::new()) }));
                    playlists
                        .expect_save()
                        .returning(|playlist| Box::pin(async move { Ok(playlist) }));
                    playlists
                },
                users,
                ..TestUnitOfWork::default()
            };
            GalleryFactoryHarness::new(unit_of_work)
        })(users, albums);
        let use_case: UseCase = PutAlbumTrack::new(Arc::clone(&harness.factory));

        // Act
        let result = use_case
            .execute(PutAlbumTrackCommand::new(1, 7, 1, 1, 5))
            .await;

        // Assert
        assert!(matches!(result, Err(PutAlbumTrackError::Unknown(_))));
        assert!(harness.rolled_back.load(Ordering::SeqCst));
        Ok(())
    }
}
