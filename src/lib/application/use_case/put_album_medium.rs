//! The `PutAlbumMedium` use case.

use crate::application::authorization::authorize;
use crate::application::{HolderError, ensure_resource};
use crate::domain::model::{ChildKind, ResourceKind, ResourceRef, Visibility};
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use tracing::warn;

use crate::application::port::{
    PutAlbumMediumCommand, PutAlbumMediumError, PutAlbumMediumResponse, PutAlbumMediumUseCase,
};
use crate::domain::model::{Action, MediumIndex, MusicMedium};
use crate::domain::port::{
    IdentityUnitOfWork, LibraryUnitOfWork, MusicAlbumFilter, MusicAlbumRepository as _,
    RepositoryError, UnitOfWork as _, UnitOfWorkFactory, UserFilter, UserRepository as _,
    UserUnitOfWork,
};

pub(crate) struct PutAlbumMedium<F> {
    unit_of_work_factory: Arc<F>,
}

impl<F: UnitOfWorkFactory> PutAlbumMedium<F> {
    #[must_use]
    pub(crate) fn new(unit_of_work_factory: Arc<F>) -> Self {
        Self {
            unit_of_work_factory,
        }
    }
}

impl<F> PutAlbumMediumUseCase for PutAlbumMedium<F>
where
    F: UnitOfWorkFactory,
    F::Uow: IdentityUnitOfWork + LibraryUnitOfWork + UserUnitOfWork,
{
    fn execute<'future>(
        &'future self,
        command: PutAlbumMediumCommand,
    ) -> Pin<
        Box<
            dyn Future<Output = Result<PutAlbumMediumResponse, PutAlbumMediumError>>
                + Send
                + 'future,
        >,
    > {
        let unit_of_work_factory = Arc::clone(&self.unit_of_work_factory);

        Box::pin(async move {
            let mut unit_of_work = unit_of_work_factory
                .begin_write()
                .await
                .map_err(|error| PutAlbumMediumError::Unknown(error.into()))?;

            let result = async {
                let caller = unit_of_work
                    .users()
                    .search(&UserFilter {
                        id: Some(command.caller_id()),
                        ..UserFilter::default()
                    })
                    .await
                    .map_err(|error| PutAlbumMediumError::Unknown(error.into()))?
                    .into_iter()
                    .next()
                    .ok_or(PutAlbumMediumError::NoSuchCaller)?;

                let album = unit_of_work
                    .music_albums()
                    .search(&MusicAlbumFilter {
                        id: Some(command.album_id()),
                        ..MusicAlbumFilter::default()
                    })
                    .await
                    .map_err(|error| PutAlbumMediumError::Unknown(error.into()))?
                    .into_iter()
                    .next()
                    .ok_or(PutAlbumMediumError::NoSuchAlbum)?;

                authorize(
                    &mut unit_of_work.resources(),
                    &caller,
                    ResourceRef::new(ResourceKind::MusicAlbum, album.id()),
                    Action::View,
                    None,
                )
                .await
                .map_err(|_| PutAlbumMediumError::NoSuchAlbum)?;
                authorize(
                    &mut unit_of_work.resources(),
                    &caller,
                    ResourceRef::new(ResourceKind::MusicAlbum, album.id()),
                    Action::CreateChild,
                    Some(ChildKind::MusicMedium),
                )
                .await
                .map_err(|error| {
                    if error.conceals() {
                        PutAlbumMediumError::NoSuchAlbum
                    } else {
                        PutAlbumMediumError::Forbidden
                    }
                })?;

                if album.id() == 0 {
                    return Err(PutAlbumMediumError::DefaultAlbum);
                }

                let medium = MediumIndex::from_wire(command.medium_type(), command.medium_index())
                    .ok_or_else(|| {
                        warn!(
                            target: "security",
                            event = "input_validation_failed",
                            field = %"medium_type",
                            reason = %"invalid_value",
                            "rejected a client-supplied value"
                        );
                        PutAlbumMediumError::InvalidMediumType
                    })?;

                let existed = album
                    .mediums()
                    .iter()
                    .any(|stored| stored.index().index() == command.medium_index());

                let tracks = album
                    .mediums()
                    .iter()
                    .find(|stored| stored.index() == medium)
                    .map(|stored| stored.tracks().to_vec())
                    .unwrap_or_default();
                let stored_medium = unit_of_work
                    .music_albums()
                    .save_medium(album.id(), MusicMedium::new(medium, tracks))
                    .await
                    .map_err(|error| {
                        if matches!(error, RepositoryError::Conflict) {
                            PutAlbumMediumError::Conflict
                        } else {
                            PutAlbumMediumError::Unknown(error.into())
                        }
                    })?
                    .ok_or(PutAlbumMediumError::NoSuchAlbum)?;

                let medium_id = unit_of_work
                    .music_albums()
                    .medium_id(album.id(), command.medium_index())
                    .await
                    .map_err(|error| PutAlbumMediumError::Unknown(error.into()))?
                    .ok_or(PutAlbumMediumError::NoSuchAlbum)?;

                ensure_resource(
                    &mut unit_of_work,
                    ResourceRef::new(ResourceKind::MusicAlbum, album.id()),
                    ResourceRef::new(ResourceKind::Catalogue, 0),
                    Visibility::Public,
                )
                .await
                .map_err(|error| match error {
                    HolderError::Conflict => PutAlbumMediumError::Conflict,
                    HolderError::Unknown(source) => PutAlbumMediumError::Unknown(source),
                })?;
                ensure_resource(
                    &mut unit_of_work,
                    ResourceRef::new(ResourceKind::MusicMedium, medium_id),
                    ResourceRef::new(ResourceKind::MusicAlbum, album.id()),
                    Visibility::Public,
                )
                .await
                .map_err(|error| match error {
                    HolderError::Conflict => PutAlbumMediumError::Conflict,
                    HolderError::Unknown(source) => PutAlbumMediumError::Unknown(source),
                })?;

                let stored = unit_of_work
                    .music_albums()
                    .search(&MusicAlbumFilter {
                        id: Some(album.id()),
                        ..MusicAlbumFilter::default()
                    })
                    .await
                    .map_err(|error| PutAlbumMediumError::Unknown(error.into()))?
                    .into_iter()
                    .next()
                    .ok_or(PutAlbumMediumError::NoSuchAlbum)?;

                Ok(PutAlbumMediumResponse::new(
                    stored,
                    stored_medium.index().index(),
                    !existed,
                ))
            }
            .await;

            match result {
                Ok(value) => {
                    unit_of_work
                        .commit()
                        .await
                        .map_err(|error| PutAlbumMediumError::Unknown(error.into()))?;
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

    use crate::domain::model::{MusicAlbum, MusicMedium, Role, User};

    use crate::domain::port::{MockMusicAlbumRepository, MockUserRepository};

    use crate::test_helpers::*;
    use std::error::Error;
    use std::sync::atomic::Ordering;

    type UseCase = PutAlbumMedium<TestFactory>;

    fn album_with_cd(id: NumericID) -> Result<MusicAlbum, Box<dyn Error>> {
        sample_album(id, vec![MusicMedium::new(MediumIndex::Cd(1), Vec::new())])
    }

    #[tokio::test]
    async fn put_album_medium_creates_the_medium() -> Result<(), Box<dyn Error>> {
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
        })(&mut albums, sample_album(7, Vec::new())?);
        albums
            .expect_save_medium()
            .times(1)
            .withf(|album_id, medium| *album_id == 7 && medium.index() == MediumIndex::Cd(1))
            .returning(|_, medium| Box::pin(async move { Ok(Some(medium)) }));
        albums
            .expect_medium_id()
            .times(1)
            .withf(|album_id, medium_index| *album_id == 7 && *medium_index == 1)
            .return_once(|_, _| Box::pin(async { Ok(Some(11)) }));
        let stored = album_with_cd(7)?;
        albums.expect_search().times(1).return_once(move |_| {
            let found = stored.clone();
            Box::pin(async move { Ok(vec![found]) })
        });
        let harness = (move |users: MockUserRepository,
                             albums: MockMusicAlbumRepository|
              -> GalleryFactoryHarness {
            let unit_of_work = TestUnitOfWork {
                music_albums: albums,
                users,
                ..TestUnitOfWork::default()
            };
            GalleryFactoryHarness::new(unit_of_work)
        })(users, albums);
        let use_case: UseCase = PutAlbumMedium::new(Arc::clone(&harness.factory));

        // Act
        let response = use_case
            .execute(PutAlbumMediumCommand::new(1, 7, 1, "CD".to_owned()))
            .await?;

        // Assert
        assert!(response.created());
        assert_eq!(response.medium_index(), 1);
        assert!(harness.committed.load(Ordering::SeqCst));
        Ok(())
    }

    #[tokio::test]
    async fn put_album_medium_retypes_the_medium() -> Result<(), Box<dyn Error>> {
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
        })(&mut albums, album_with_cd(7)?);
        albums
            .expect_save_medium()
            .times(1)
            .returning(|_, medium| Box::pin(async move { Ok(Some(medium)) }));
        albums
            .expect_medium_id()
            .times(1)
            .withf(|album_id, medium_index| *album_id == 7 && *medium_index == 1)
            .return_once(|_, _| Box::pin(async { Ok(Some(11)) }));
        let stored = sample_album(
            7,
            vec![MusicMedium::new(MediumIndex::Digital(1), Vec::new())],
        )?;
        albums.expect_search().times(1).return_once(move |_| {
            let found = stored.clone();
            Box::pin(async move { Ok(vec![found]) })
        });
        let harness = (move |users: MockUserRepository,
                             albums: MockMusicAlbumRepository|
              -> GalleryFactoryHarness {
            let unit_of_work = TestUnitOfWork {
                music_albums: albums,
                users,
                ..TestUnitOfWork::default()
            };
            GalleryFactoryHarness::new(unit_of_work)
        })(users, albums);
        let use_case: UseCase = PutAlbumMedium::new(Arc::clone(&harness.factory));

        // Act
        let response = use_case
            .execute(PutAlbumMediumCommand::new(1, 7, 1, "DIGITAL".to_owned()))
            .await?;

        // Assert
        assert!(!response.created());
        Ok(())
    }

    #[tokio::test]
    async fn put_album_medium_rejects_an_unknown_type() -> Result<(), Box<dyn Error>> {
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
        })(&mut albums, sample_album(7, Vec::new())?);
        let harness = (move |users: MockUserRepository,
                             albums: MockMusicAlbumRepository|
              -> GalleryFactoryHarness {
            let unit_of_work = TestUnitOfWork {
                music_albums: albums,
                users,
                ..TestUnitOfWork::default()
            };
            GalleryFactoryHarness::new(unit_of_work)
        })(users, albums);
        let use_case: UseCase = PutAlbumMedium::new(Arc::clone(&harness.factory));

        // Act
        let result = use_case
            .execute(PutAlbumMediumCommand::new(1, 7, 1, "VINYL".to_owned()))
            .await;

        // Assert
        assert!(matches!(
            result,
            Err(PutAlbumMediumError::InvalidMediumType)
        ));
        assert!(harness.rolled_back.load(Ordering::SeqCst));
        Ok(())
    }

    #[tokio::test]
    async fn put_album_medium_rejects_the_default_album() -> Result<(), Box<dyn Error>> {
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
        })(&mut albums, sample_album(0, Vec::new())?);
        let harness = (move |users: MockUserRepository,
                             albums: MockMusicAlbumRepository|
              -> GalleryFactoryHarness {
            let unit_of_work = TestUnitOfWork {
                music_albums: albums,
                users,
                ..TestUnitOfWork::default()
            };
            GalleryFactoryHarness::new(unit_of_work)
        })(users, albums);
        let use_case: UseCase = PutAlbumMedium::new(Arc::clone(&harness.factory));

        // Act
        let result = use_case
            .execute(PutAlbumMediumCommand::new(1, 0, 1, "CD".to_owned()))
            .await;

        // Assert
        assert!(matches!(result, Err(PutAlbumMediumError::DefaultAlbum)));
        Ok(())
    }

    #[tokio::test]
    async fn put_album_medium_unknown_album_returns_no_such_album() -> Result<(), Box<dyn Error>> {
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
                             albums: MockMusicAlbumRepository|
              -> GalleryFactoryHarness {
            let unit_of_work = TestUnitOfWork {
                music_albums: albums,
                users,
                ..TestUnitOfWork::default()
            };
            GalleryFactoryHarness::new(unit_of_work)
        })(users, albums);
        let use_case: UseCase = PutAlbumMedium::new(Arc::clone(&harness.factory));

        // Act
        let result = use_case
            .execute(PutAlbumMediumCommand::new(1, 404, 1, "CD".to_owned()))
            .await;

        // Assert
        assert!(matches!(result, Err(PutAlbumMediumError::NoSuchAlbum)));
        Ok(())
    }

    #[tokio::test]
    async fn put_album_medium_protected_medium_is_conflict() -> Result<(), Box<dyn Error>> {
        // Arrange: the stored medium refuses the write.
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
        })(&mut albums, sample_album(7, Vec::new())?);
        albums
            .expect_save_medium()
            .times(1)
            .returning(|_, _| Box::pin(async { Err(RepositoryError::Conflict) }));
        let harness = (move |users: MockUserRepository,
                             albums: MockMusicAlbumRepository|
              -> GalleryFactoryHarness {
            let unit_of_work = TestUnitOfWork {
                music_albums: albums,
                users,
                ..TestUnitOfWork::default()
            };
            GalleryFactoryHarness::new(unit_of_work)
        })(users, albums);
        let use_case: UseCase = PutAlbumMedium::new(Arc::clone(&harness.factory));

        // Act
        let result = use_case
            .execute(PutAlbumMediumCommand::new(1, 7, 1, "CD".to_owned()))
            .await;

        // Assert
        assert!(matches!(result, Err(PutAlbumMediumError::Conflict)));
        Ok(())
    }
}
