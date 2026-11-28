//! The `UpdateMusicAlbum` use case.

use crate::application::authorization::authorize;
use crate::application::{CoverAttachError, FieldUpdate, attach_cover, cover_is_viewable};
use crate::domain::model::{ResourceKind, ResourceRef};
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use tracing::warn;

use crate::application::port::{
    UpdateMusicAlbumCommand, UpdateMusicAlbumError, UpdateMusicAlbumResponse,
    UpdateMusicAlbumUseCase,
};
use crate::domain::model::{Action, MusicAlbum};
use crate::domain::port::{
    IdentityUnitOfWork, LibraryUnitOfWork, MusicAlbumFilter, MusicAlbumRepository as _,
    MusicGroupFilter, MusicGroupRepository as _, RepositoryError, UnitOfWork as _,
    UnitOfWorkFactory, UserFilter, UserRepository as _, UserUnitOfWork,
};
use crate::domain::service::{NamePolicy, NamePolicyError};

pub(crate) struct UpdateMusicAlbum<F> {
    unit_of_work_factory: Arc<F>,
}

impl<F: UnitOfWorkFactory> UpdateMusicAlbum<F> {
    #[must_use]
    pub(crate) fn new(unit_of_work_factory: Arc<F>) -> Self {
        Self {
            unit_of_work_factory,
        }
    }
}

impl<F> UpdateMusicAlbumUseCase for UpdateMusicAlbum<F>
where
    F: UnitOfWorkFactory,
    F::Uow: IdentityUnitOfWork + LibraryUnitOfWork + UserUnitOfWork,
{
    fn execute<'future>(
        &'future self,
        command: UpdateMusicAlbumCommand,
    ) -> Pin<
        Box<
            dyn Future<Output = Result<UpdateMusicAlbumResponse, UpdateMusicAlbumError>>
                + Send
                + 'future,
        >,
    > {
        let unit_of_work_factory = Arc::clone(&self.unit_of_work_factory);

        Box::pin(async move {
            let mut unit_of_work = unit_of_work_factory
                .begin_write()
                .await
                .map_err(|error| UpdateMusicAlbumError::Unknown(error.into()))?;

            let result = async {
                let caller = unit_of_work
                    .users()
                    .search(&UserFilter {
                        id: Some(command.caller_id()),
                        ..UserFilter::default()
                    })
                    .await
                    .map_err(|error| UpdateMusicAlbumError::Unknown(error.into()))?
                    .into_iter()
                    .next()
                    .ok_or(UpdateMusicAlbumError::NoSuchCaller)?;

                let album = unit_of_work
                    .music_albums()
                    .search(&MusicAlbumFilter {
                        id: Some(command.album_id()),
                        ..MusicAlbumFilter::default()
                    })
                    .await
                    .map_err(|error| UpdateMusicAlbumError::Unknown(error.into()))?
                    .into_iter()
                    .next()
                    .ok_or(UpdateMusicAlbumError::NoSuchAlbum)?;

                authorize(
                    &mut unit_of_work.resources(),
                    &caller,
                    ResourceRef::new(ResourceKind::MusicAlbum, album.id()),
                    Action::View,
                    None,
                )
                .await
                .map_err(|_| UpdateMusicAlbumError::NoSuchAlbum)?;
                authorize(
                    &mut unit_of_work.resources(),
                    &caller,
                    ResourceRef::new(ResourceKind::MusicAlbum, album.id()),
                    Action::EditMetadata,
                    None,
                )
                .await
                .map_err(|error| {
                    if error.conceals() {
                        UpdateMusicAlbumError::NoSuchAlbum
                    } else {
                        UpdateMusicAlbumError::Forbidden
                    }
                })?;

                let name = match command.name() {
                    Some(requested) => {
                        NamePolicy::validate(requested.to_owned()).map_err(|error| match error {
                            NamePolicyError::Empty => {
                                warn!(
                                    target: "security",
                                    event = "input_validation_failed",
                                    field = %"name",
                                    reason = %"empty",
                                    "rejected a client-supplied value"
                                );
                                UpdateMusicAlbumError::InvalidName
                            }
                            NamePolicyError::SurroundingWhitespace => {
                                warn!(
                                    target: "security",
                                    event = "input_validation_failed",
                                    field = %"name",
                                    reason = %"surrounding_whitespace",
                                    "rejected a client-supplied value"
                                );
                                UpdateMusicAlbumError::InvalidName
                            }
                            NamePolicyError::TooLong => {
                                warn!(
                                    target: "security",
                                    event = "input_validation_failed",
                                    field = %"name",
                                    reason = %"too_long",
                                    "rejected a client-supplied value"
                                );
                                UpdateMusicAlbumError::NameTooLong
                            }
                        })?
                    }
                    None => album.name().to_owned(),
                };
                let music_group_id = match command.music_group_id() {
                    Some(group_id) => {
                        if unit_of_work
                            .music_groups()
                            .search(&MusicGroupFilter {
                                id: Some(group_id),
                                ..MusicGroupFilter::default()
                            })
                            .await
                            .map_err(|error| UpdateMusicAlbumError::Unknown(error.into()))?
                            .is_empty()
                        {
                            return Err(UpdateMusicAlbumError::NoSuchGroup);
                        }
                        group_id
                    }
                    None => album.music_group_id(),
                };

                if command.name().is_some() || command.music_group_id().is_some() {
                    let collisions = unit_of_work
                        .music_albums()
                        .search(&MusicAlbumFilter {
                            music_group_id: Some(music_group_id),
                            name: Some(name.clone()),
                            ..MusicAlbumFilter::default()
                        })
                        .await
                        .map_err(|error| UpdateMusicAlbumError::Unknown(error.into()))?;
                    if collisions
                        .iter()
                        .any(|collision| collision.id() != album.id())
                    {
                        return Err(UpdateMusicAlbumError::Conflict);
                    }
                }

                let genres = match command.genres() {
                    Some(requested) => {
                        if requested.iter().any(String::is_empty) {
                            warn!(
                                target: "security",
                                event = "input_validation_failed",
                                field = %"genres",
                                reason = %"empty",
                                "rejected a client-supplied value"
                            );
                            return Err(UpdateMusicAlbumError::InvalidGenre);
                        }
                        requested.to_vec()
                    }
                    None => album.genre_ids().to_vec(),
                };
                let release_date = command.release_date().resolve(album.release_date());
                let production_type = command.production_type().resolve(album.production_type());
                if let FieldUpdate::Set(cover_image_id) = command.cover_image_id()
                    && !cover_is_viewable(&mut unit_of_work, &caller, Some(cover_image_id)).await
                {
                    return Err(UpdateMusicAlbumError::Conflict);
                }
                let cover_image_id = command.cover_image_id().resolve(album.cover_image_id());

                let updated = MusicAlbum::try_new(
                    album.id(),
                    name,
                    release_date,
                    production_type,
                    genres,
                    music_group_id,
                    album.music_group_ids().map(<[_]>::to_vec),
                    cover_image_id,
                    album.mediums().to_vec(),
                )
                .map_err(|_| UpdateMusicAlbumError::InvalidName)?;

                let stored = unit_of_work
                    .music_albums()
                    .save(updated)
                    .await
                    .map_err(|error| {
                        if matches!(
                            error,
                            RepositoryError::AlreadyExist
                                | RepositoryError::Conflict
                                | RepositoryError::DataIntegrityViolation
                        ) {
                            UpdateMusicAlbumError::Conflict
                        } else {
                            UpdateMusicAlbumError::Unknown(error.into())
                        }
                    })?;

                attach_cover(
                    &mut unit_of_work,
                    &caller,
                    ResourceRef::new(ResourceKind::MusicAlbum, stored.id()),
                    Some(0),
                    cover_image_id,
                )
                .await
                .map_err(|error| match error {
                    CoverAttachError::Conflict => UpdateMusicAlbumError::Conflict,
                    CoverAttachError::Unknown(source) => UpdateMusicAlbumError::Unknown(source),
                })?;

                Ok(UpdateMusicAlbumResponse::new(stored))
            }
            .await;

            match result {
                Ok(value) => {
                    unit_of_work
                        .commit()
                        .await
                        .map_err(|error| UpdateMusicAlbumError::Unknown(error.into()))?;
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
    use crate::application::FieldUpdate;

    use crate::domain::NumericID;

    use crate::domain::model::{MusicGroup, Role, User};

    use crate::domain::port::{
        MockMusicAlbumRepository, MockMusicGroupRepository, MockUserRepository,
    };

    use crate::test_helpers::*;
    use chrono::NaiveDate;
    use std::error::Error;
    use std::sync::atomic::Ordering;

    type UseCase = UpdateMusicAlbum<TestFactory>;

    #[tokio::test]
    async fn update_music_album_changes_the_date_and_genres() -> Result<(), Box<dyn Error>> {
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
        let stored = sample_album(7, Vec::new())?;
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
        })(&mut albums, stored);
        albums
            .expect_save()
            .times(1)
            .withf(|album| {
                album.id() == 7
                    && album.genre_ids() == ["JAZZ".to_owned()]
                    && album.release_date() == NaiveDate::from_ymd_opt(1959, 8, 17)
            })
            .returning(|album| Box::pin(async move { Ok(album) }));
        let harness = (move |users: MockUserRepository,
                             albums: MockMusicAlbumRepository,
                             groups: MockMusicGroupRepository|
              -> GalleryFactoryHarness {
            let unit_of_work = TestUnitOfWork {
                music_albums: albums,
                music_groups: groups,
                users,
                ..TestUnitOfWork::default()
            };
            GalleryFactoryHarness::new(unit_of_work)
        })(users, albums, MockMusicGroupRepository::new());
        let use_case: UseCase = UpdateMusicAlbum::new(Arc::clone(&harness.factory));

        // Act
        let response = use_case
            .execute(UpdateMusicAlbumCommand::new(
                1,
                7,
                None,
                None,
                FieldUpdate::Set(album_release_date()),
                FieldUpdate::Absent,
                Some(vec!["JAZZ".to_owned()]),
                FieldUpdate::Absent,
            ))
            .await?;

        // Assert
        assert_eq!(response.album().genre_ids(), ["JAZZ".to_owned()]);
        assert!(harness.committed.load(Ordering::SeqCst));
        Ok(())
    }

    #[tokio::test]
    async fn update_music_album_unknown_cover_is_conflict() -> Result<(), Box<dyn Error>> {
        // Arrange: the replacement cover resolves to no image, so the cover rule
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
        let stored = sample_album(7, Vec::new())?;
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
        })(&mut albums, stored);
        albums.expect_save().times(0);
        let harness = (move |users: MockUserRepository,
                             albums: MockMusicAlbumRepository,
                             groups: MockMusicGroupRepository|
              -> GalleryFactoryHarness {
            let unit_of_work = TestUnitOfWork {
                music_albums: albums,
                music_groups: groups,
                users,
                ..TestUnitOfWork::default()
            };
            GalleryFactoryHarness::new(unit_of_work).with_unknown_images()
        })(users, albums, MockMusicGroupRepository::new());
        let use_case: UseCase = UpdateMusicAlbum::new(Arc::clone(&harness.factory));

        // Act
        let result = use_case
            .execute(UpdateMusicAlbumCommand::new(
                1,
                7,
                None,
                None,
                FieldUpdate::Absent,
                FieldUpdate::Absent,
                None,
                FieldUpdate::Set(9),
            ))
            .await;

        // Assert
        assert!(matches!(result, Err(UpdateMusicAlbumError::Conflict)));
        assert!(harness.rolled_back.load(Ordering::SeqCst));
        Ok(())
    }

    #[tokio::test]
    async fn update_music_album_clears_an_optional_value() -> Result<(), Box<dyn Error>> {
        // Arrange: the album carries a release date.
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
        let stored = sample_album(7, Vec::new())?;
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
        })(&mut albums, stored);
        albums
            .expect_save()
            .times(1)
            .withf(|album| album.release_date().is_none())
            .returning(|album| Box::pin(async move { Ok(album) }));
        let harness = (move |users: MockUserRepository,
                             albums: MockMusicAlbumRepository,
                             groups: MockMusicGroupRepository|
              -> GalleryFactoryHarness {
            let unit_of_work = TestUnitOfWork {
                music_albums: albums,
                music_groups: groups,
                users,
                ..TestUnitOfWork::default()
            };
            GalleryFactoryHarness::new(unit_of_work)
        })(users, albums, MockMusicGroupRepository::new());
        let use_case: UseCase = UpdateMusicAlbum::new(Arc::clone(&harness.factory));

        // Act
        let response = use_case
            .execute(UpdateMusicAlbumCommand::new(
                1,
                7,
                None,
                None,
                FieldUpdate::Clear,
                FieldUpdate::Absent,
                None,
                FieldUpdate::Absent,
            ))
            .await?;

        // Assert
        assert!(response.album().release_date().is_none());
        Ok(())
    }

    #[tokio::test]
    async fn update_music_album_group_collision_is_conflict() -> Result<(), Box<dyn Error>> {
        // Arrange: another album already carries the requested identity.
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
        let stored = sample_album(7, Vec::new())?;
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
        })(&mut albums, stored);
        let mut groups = MockMusicGroupRepository::new();
        let group = MusicGroup::try_new(4, "The Group".to_owned(), None)?;
        groups
            .expect_search()
            .times(1)
            .withf(|filter| filter.id == Some(4))
            .return_once(move |_| {
                let found = group.clone();
                Box::pin(async move { Ok(vec![found]) })
            });
        albums
            .expect_search()
            .times(1)
            .withf(|filter| filter.music_group_id == Some(4))
            .returning(|_| {
                let collision = sample_album(8, Vec::new()).ok();
                Box::pin(async move { Ok(collision.into_iter().collect()) })
            });
        let harness = (move |users: MockUserRepository,
                             albums: MockMusicAlbumRepository,
                             groups: MockMusicGroupRepository|
              -> GalleryFactoryHarness {
            let unit_of_work = TestUnitOfWork {
                music_albums: albums,
                music_groups: groups,
                users,
                ..TestUnitOfWork::default()
            };
            GalleryFactoryHarness::new(unit_of_work)
        })(users, albums, groups);
        let use_case: UseCase = UpdateMusicAlbum::new(Arc::clone(&harness.factory));

        // Act
        let result = use_case
            .execute(UpdateMusicAlbumCommand::new(
                1,
                7,
                Some("Album 8".to_owned()),
                Some(4),
                FieldUpdate::Absent,
                FieldUpdate::Absent,
                None,
                FieldUpdate::Absent,
            ))
            .await;

        // Assert
        assert!(matches!(result, Err(UpdateMusicAlbumError::Conflict)));
        assert!(harness.rolled_back.load(Ordering::SeqCst));
        Ok(())
    }

    #[tokio::test]
    async fn update_music_album_unknown_group_is_unprocessable() -> Result<(), Box<dyn Error>> {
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
        let stored = sample_album(7, Vec::new())?;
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
        })(&mut albums, stored);
        let mut groups = MockMusicGroupRepository::new();
        groups
            .expect_search()
            .times(1)
            .returning(|_| Box::pin(async { Ok(Vec::new()) }));
        let harness = (move |users: MockUserRepository,
                             albums: MockMusicAlbumRepository,
                             groups: MockMusicGroupRepository|
              -> GalleryFactoryHarness {
            let unit_of_work = TestUnitOfWork {
                music_albums: albums,
                music_groups: groups,
                users,
                ..TestUnitOfWork::default()
            };
            GalleryFactoryHarness::new(unit_of_work)
        })(users, albums, groups);
        let use_case: UseCase = UpdateMusicAlbum::new(Arc::clone(&harness.factory));

        // Act
        let result = use_case
            .execute(UpdateMusicAlbumCommand::new(
                1,
                7,
                None,
                Some(404),
                FieldUpdate::Absent,
                FieldUpdate::Absent,
                None,
                FieldUpdate::Absent,
            ))
            .await;

        // Assert
        assert!(matches!(result, Err(UpdateMusicAlbumError::NoSuchGroup)));
        Ok(())
    }

    #[tokio::test]
    async fn update_music_album_empty_name_is_unprocessable() -> Result<(), Box<dyn Error>> {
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
        let stored = sample_album(7, Vec::new())?;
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
        })(&mut albums, stored);
        let harness = (move |users: MockUserRepository,
                             albums: MockMusicAlbumRepository,
                             groups: MockMusicGroupRepository|
              -> GalleryFactoryHarness {
            let unit_of_work = TestUnitOfWork {
                music_albums: albums,
                music_groups: groups,
                users,
                ..TestUnitOfWork::default()
            };
            GalleryFactoryHarness::new(unit_of_work)
        })(users, albums, MockMusicGroupRepository::new());
        let use_case: UseCase = UpdateMusicAlbum::new(Arc::clone(&harness.factory));

        // Act
        let result = use_case
            .execute(UpdateMusicAlbumCommand::new(
                1,
                7,
                Some("   ".to_owned()),
                None,
                FieldUpdate::Absent,
                FieldUpdate::Absent,
                None,
                FieldUpdate::Absent,
            ))
            .await;

        // Assert
        assert!(matches!(result, Err(UpdateMusicAlbumError::InvalidName)));
        Ok(())
    }

    #[tokio::test]
    async fn update_music_album_unknown_album_returns_no_such_album() -> Result<(), Box<dyn Error>>
    {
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
        albums
            .expect_search()
            .times(1)
            .returning(|_| Box::pin(async { Ok(Vec::new()) }));
        let harness = (move |users: MockUserRepository,
                             albums: MockMusicAlbumRepository,
                             groups: MockMusicGroupRepository|
              -> GalleryFactoryHarness {
            let unit_of_work = TestUnitOfWork {
                music_albums: albums,
                music_groups: groups,
                users,
                ..TestUnitOfWork::default()
            };
            GalleryFactoryHarness::new(unit_of_work)
        })(users, albums, MockMusicGroupRepository::new());
        let use_case: UseCase = UpdateMusicAlbum::new(Arc::clone(&harness.factory));

        // Act
        let result = use_case
            .execute(UpdateMusicAlbumCommand::new(
                1,
                404,
                None,
                None,
                FieldUpdate::Absent,
                FieldUpdate::Absent,
                None,
                FieldUpdate::Absent,
            ))
            .await;

        // Assert
        assert!(matches!(result, Err(UpdateMusicAlbumError::NoSuchAlbum)));
        Ok(())
    }

    #[tokio::test]
    async fn update_music_album_dependency_failure_returns_unknown() -> Result<(), Box<dyn Error>> {
        // Arrange: the album load fails at the port.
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
        albums
            .expect_search()
            .times(1)
            .returning(|_| Box::pin(async { Err(RepositoryError::Unavailable) }));
        let harness = (move |users: MockUserRepository,
                             albums: MockMusicAlbumRepository,
                             groups: MockMusicGroupRepository|
              -> GalleryFactoryHarness {
            let unit_of_work = TestUnitOfWork {
                music_albums: albums,
                music_groups: groups,
                users,
                ..TestUnitOfWork::default()
            };
            GalleryFactoryHarness::new(unit_of_work)
        })(users, albums, MockMusicGroupRepository::new());
        let use_case: UseCase = UpdateMusicAlbum::new(Arc::clone(&harness.factory));

        // Act
        let result = use_case
            .execute(UpdateMusicAlbumCommand::new(
                1,
                7,
                None,
                None,
                FieldUpdate::Absent,
                FieldUpdate::Absent,
                None,
                FieldUpdate::Absent,
            ))
            .await;

        // Assert
        assert!(matches!(result, Err(UpdateMusicAlbumError::Unknown(_))));
        assert!(harness.rolled_back.load(Ordering::SeqCst));
        Ok(())
    }
}
