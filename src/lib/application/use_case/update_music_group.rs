//! The `UpdateMusicGroup` use case.

use crate::application::authorization::authorize;
use crate::application::{CoverAttachError, FieldUpdate, attach_cover, cover_is_viewable};
use crate::domain::model::{ResourceKind, ResourceRef};
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use tracing::warn;

use crate::application::port::{
    UpdateMusicGroupCommand, UpdateMusicGroupError, UpdateMusicGroupResponse,
    UpdateMusicGroupUseCase,
};
use crate::domain::model::{Action, MusicGroup};
use crate::domain::port::{
    IdentityUnitOfWork, LibraryUnitOfWork, MusicGroupFilter, MusicGroupRepository as _,
    RepositoryError, UnitOfWork as _, UnitOfWorkFactory, UserFilter, UserRepository as _,
    UserUnitOfWork,
};
use crate::domain::service::{NamePolicy, NamePolicyError};

pub(crate) struct UpdateMusicGroup<F> {
    unit_of_work_factory: Arc<F>,
}

impl<F: UnitOfWorkFactory> UpdateMusicGroup<F> {
    #[must_use]
    pub(crate) fn new(unit_of_work_factory: Arc<F>) -> Self {
        Self {
            unit_of_work_factory,
        }
    }
}

impl<F> UpdateMusicGroupUseCase for UpdateMusicGroup<F>
where
    F: UnitOfWorkFactory,
    F::Uow: IdentityUnitOfWork + LibraryUnitOfWork + UserUnitOfWork,
{
    fn execute<'future>(
        &'future self,
        command: UpdateMusicGroupCommand,
    ) -> Pin<
        Box<
            dyn Future<Output = Result<UpdateMusicGroupResponse, UpdateMusicGroupError>>
                + Send
                + 'future,
        >,
    > {
        let unit_of_work_factory = Arc::clone(&self.unit_of_work_factory);

        Box::pin(async move {
            let mut unit_of_work = unit_of_work_factory
                .begin_write()
                .await
                .map_err(|error| UpdateMusicGroupError::Unknown(error.into()))?;

            let result = async {
                let caller = unit_of_work
                    .users()
                    .search(&UserFilter {
                        id: Some(command.caller_id()),
                        ..UserFilter::default()
                    })
                    .await
                    .map_err(|error| UpdateMusicGroupError::Unknown(error.into()))?
                    .into_iter()
                    .next()
                    .ok_or(UpdateMusicGroupError::NoSuchCaller)?;

                let group = unit_of_work
                    .music_groups()
                    .search(&MusicGroupFilter {
                        id: Some(command.group_id()),
                        ..MusicGroupFilter::default()
                    })
                    .await
                    .map_err(|error| UpdateMusicGroupError::Unknown(error.into()))?
                    .into_iter()
                    .next()
                    .ok_or(UpdateMusicGroupError::NoSuchGroup)?;

                authorize(
                    &mut unit_of_work.resources(),
                    &caller,
                    ResourceRef::new(ResourceKind::MusicGroup, group.id()),
                    Action::View,
                    None,
                )
                .await
                .map_err(|_| UpdateMusicGroupError::NoSuchGroup)?;

                authorize(
                    &mut unit_of_work.resources(),
                    &caller,
                    ResourceRef::new(ResourceKind::MusicGroup, group.id()),
                    Action::EditMetadata,
                    None,
                )
                .await
                .map_err(|error| {
                    if error.conceals() {
                        UpdateMusicGroupError::NoSuchGroup
                    } else {
                        UpdateMusicGroupError::Forbidden
                    }
                })?;

                let name = match command.name() {
                    Some(requested) => {
                        let name =
                            NamePolicy::validate(requested.to_owned()).map_err(
                                |error| match error {
                                    NamePolicyError::Empty => {
                                        warn!(
                                            target: "security",
                                            event = "input_validation_failed",
                                            field = %"name",
                                            reason = %"empty",
                                            "rejected a client-supplied value"
                                        );
                                        UpdateMusicGroupError::InvalidName
                                    }
                                    NamePolicyError::SurroundingWhitespace => {
                                        warn!(
                                            target: "security",
                                            event = "input_validation_failed",
                                            field = %"name",
                                            reason = %"surrounding_whitespace",
                                            "rejected a client-supplied value"
                                        );
                                        UpdateMusicGroupError::InvalidName
                                    }
                                    NamePolicyError::TooLong => {
                                        warn!(
                                            target: "security",
                                            event = "input_validation_failed",
                                            field = %"name",
                                            reason = %"too_long",
                                            "rejected a client-supplied value"
                                        );
                                        UpdateMusicGroupError::NameTooLong
                                    }
                                },
                            )?;
                        let collisions = unit_of_work
                            .music_groups()
                            .search(&MusicGroupFilter {
                                stage_name: Some(name.clone()),
                                ..MusicGroupFilter::default()
                            })
                            .await
                            .map_err(|error| UpdateMusicGroupError::Unknown(error.into()))?;
                        if collisions
                            .iter()
                            .any(|collision| collision.id() != group.id())
                        {
                            return Err(UpdateMusicGroupError::NameAlreadyExists);
                        }
                        name
                    }
                    None => group.stage_name().to_owned(),
                };
                if let FieldUpdate::Set(cover_image_id) = command.cover_image_id()
                    && !cover_is_viewable(&mut unit_of_work, &caller, Some(cover_image_id)).await
                {
                    return Err(UpdateMusicGroupError::InvalidCover);
                }
                let cover_image_id = command.cover_image_id().resolve(group.cover_image_id());
                let updated = MusicGroup::try_new(group.id(), name, cover_image_id)
                    .map_err(|_| UpdateMusicGroupError::InvalidName)?;

                let stored =
                    unit_of_work.music_groups().save(updated).await.map_err(
                        |error| match error {
                            RepositoryError::Conflict | RepositoryError::DataIntegrityViolation => {
                                UpdateMusicGroupError::Conflict
                            }
                            RepositoryError::AlreadyExist
                            | RepositoryError::ConcurrencyConflict
                            | RepositoryError::OperationFailed
                            | RepositoryError::Timeout
                            | RepositoryError::Unavailable
                            | RepositoryError::Unknown(_) => {
                                UpdateMusicGroupError::Unknown(error.into())
                            }
                        },
                    )?;

                attach_cover(
                    &mut unit_of_work,
                    &caller,
                    ResourceRef::new(ResourceKind::MusicGroup, stored.id()),
                    Some(0),
                    cover_image_id,
                )
                .await
                .map_err(|error| match error {
                    CoverAttachError::Conflict => UpdateMusicGroupError::Conflict,
                    CoverAttachError::Unknown(source) => UpdateMusicGroupError::Unknown(source),
                })?;

                Ok(UpdateMusicGroupResponse::new(stored))
            }
            .await;

            match result {
                Ok(value) => {
                    unit_of_work
                        .commit()
                        .await
                        .map_err(|error| UpdateMusicGroupError::Unknown(error.into()))?;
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
    use crate::application::FieldUpdate;

    use super::*;
    use crate::domain::NumericID;

    use crate::domain::model::{Role, User};

    use crate::domain::port::{
        MockMusicGroupRepository, MockResourceRepository, MockUserRepository,
    };

    use crate::test_helpers::*;
    use std::error::Error;
    use std::sync::atomic::Ordering;

    type UseCase = UpdateMusicGroup<TestFactory>;

    fn group(
        id: NumericID,
        name: &str,
        cover_image_id: Option<NumericID>,
    ) -> Result<MusicGroup, Box<dyn Error>> {
        Ok(MusicGroup::try_new(id, name.to_owned(), cover_image_id)?)
    }

    #[tokio::test]
    async fn update_music_group_renames_the_group() -> Result<(), Box<dyn Error>> {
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
        let mut groups = MockMusicGroupRepository::new();
        let stored = group(7, "The Group", Some(19))?;
        groups
            .expect_search()
            .times(1)
            .withf(|filter| filter.id == Some(7))
            .return_once(move |_| {
                let found = stored.clone();
                Box::pin(async move { Ok(vec![found]) })
            });
        groups
            .expect_search()
            .times(1)
            .withf(|filter| filter.stage_name.as_deref() == Some("The Renamed"))
            .returning(|_| Box::pin(async { Ok(Vec::new()) }));
        let renamed = group(7, "The Renamed", Some(19))?;
        groups
            .expect_save()
            .times(1)
            .withf(|group| {
                group.id() == 7
                    && group.stage_name() == "The Renamed"
                    && group.cover_image_id() == Some(19)
            })
            .return_once(move |_| {
                let saved = renamed.clone();
                Box::pin(async move { Ok(saved) })
            });
        let harness = (move |users: MockUserRepository,
                             groups: MockMusicGroupRepository|
              -> GalleryFactoryHarness {
            let unit_of_work = TestUnitOfWork {
                music_groups: groups,
                users,
                ..TestUnitOfWork::default()
            };
            GalleryFactoryHarness::new(unit_of_work)
        })(users, groups);
        let use_case: UseCase = UpdateMusicGroup::new(Arc::clone(&harness.factory));

        // Act
        let response = use_case
            .execute(UpdateMusicGroupCommand::new(
                1,
                7,
                Some("The Renamed".to_owned()),
                FieldUpdate::Absent,
            ))
            .await?;

        // Assert
        assert_eq!(response.group().stage_name(), "The Renamed");
        assert_eq!(
            response.group().cover_image_id(),
            Some(19),
            "an update that names no cover keeps the stored artwork"
        );
        assert!(harness.committed.load(Ordering::SeqCst));
        Ok(())
    }

    #[tokio::test]
    async fn update_music_group_attaches_a_cover() -> Result<(), Box<dyn Error>> {
        // Arrange: a group without artwork.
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
        let mut groups = MockMusicGroupRepository::new();
        let stored = group(7, "The Group", None)?;
        groups.expect_search().times(1).return_once(move |_| {
            let found = stored.clone();
            Box::pin(async move { Ok(vec![found]) })
        });
        let covered = group(7, "The Group", Some(19))?;
        groups
            .expect_save()
            .times(1)
            .withf(|group| group.stage_name() == "The Group" && group.cover_image_id() == Some(19))
            .return_once(move |_| {
                let saved = covered.clone();
                Box::pin(async move { Ok(saved) })
            });
        let harness = (move |users: MockUserRepository,
                             groups: MockMusicGroupRepository|
              -> GalleryFactoryHarness {
            let unit_of_work = TestUnitOfWork {
                music_groups: groups,
                users,
                ..TestUnitOfWork::default()
            };
            GalleryFactoryHarness::new(unit_of_work)
        })(users, groups);
        let use_case: UseCase = UpdateMusicGroup::new(Arc::clone(&harness.factory));

        // Act
        let response = use_case
            .execute(UpdateMusicGroupCommand::new(
                1,
                7,
                None,
                FieldUpdate::Set(19),
            ))
            .await?;

        // Assert
        assert_eq!(response.group().cover_image_id(), Some(19));
        Ok(())
    }

    #[tokio::test]
    async fn update_music_group_unreadable_cover_returns_invalid_cover()
    -> Result<(), Box<dyn Error>> {
        // Arrange: the caller may edit the group but not view the image.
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
        let mut groups = MockMusicGroupRepository::new();
        let stored = group(7, "The Group", None)?;
        groups.expect_search().times(1).return_once(move |_| {
            let found = stored.clone();
            Box::pin(async move { Ok(vec![found]) })
        });
        groups.expect_save().times(0);
        let mut resources = MockResourceRepository::new();
        resources.expect_search().returning(|filter, caller| {
            let user_id = caller.id();
            if filter.kind == Some(crate::domain::model::ResourceKind::File) {
                return Box::pin(async { Ok(Vec::new()) });
            }
            let resource = crate::domain::model::Resource::from_stored(
                1,
                filter
                    .kind
                    .unwrap_or(crate::domain::model::ResourceKind::Library),
                filter.entity_id.unwrap_or_default(),
                Some(user_id),
                None,
                crate::domain::model::Visibility::Private,
            );
            let grant = crate::domain::model::Grant::from_stored(
                1,
                crate::domain::model::Principal::User(user_id),
                1,
                crate::domain::model::ResourceRole::Downloader,
                crate::domain::model::ChildKind::All,
                crate::domain::model::GrantEffect::Allow,
            );
            Box::pin(async move {
                Ok(vec![crate::domain::model::ResourceAccess::new(
                    resource,
                    Vec::new(),
                    vec![grant],
                    Vec::new(),
                )])
            })
        });
        let unit_of_work = TestUnitOfWork {
            music_groups: groups,
            resources,
            users,
            ..TestUnitOfWork::default()
        };
        let harness = GalleryFactoryHarness::new(unit_of_work);
        let use_case: UseCase = UpdateMusicGroup::new(Arc::clone(&harness.factory));

        // Act
        let result = use_case
            .execute(UpdateMusicGroupCommand::new(
                1,
                7,
                None,
                FieldUpdate::Set(19),
            ))
            .await;

        // Assert
        assert!(matches!(result, Err(UpdateMusicGroupError::InvalidCover)));
        assert!(harness.rolled_back.load(Ordering::SeqCst));
        Ok(())
    }
    #[tokio::test]
    async fn update_music_group_duplicate_name_returns_name_already_exists()
    -> Result<(), Box<dyn Error>> {
        // Arrange: another group carries the requested name.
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
        let mut groups = MockMusicGroupRepository::new();
        let stored = group(7, "The Group", None)?;
        groups.expect_search().times(1).return_once(move |_| {
            let found = stored.clone();
            Box::pin(async move { Ok(vec![found]) })
        });
        let collision = group(8, "The Renamed", None)?;
        groups.expect_search().times(1).return_once(move |_| {
            let found = vec![collision.clone()];
            Box::pin(async move { Ok(found) })
        });
        let harness = (move |users: MockUserRepository,
                             groups: MockMusicGroupRepository|
              -> GalleryFactoryHarness {
            let unit_of_work = TestUnitOfWork {
                music_groups: groups,
                users,
                ..TestUnitOfWork::default()
            };
            GalleryFactoryHarness::new(unit_of_work)
        })(users, groups);
        let use_case: UseCase = UpdateMusicGroup::new(Arc::clone(&harness.factory));

        // Act
        let result = use_case
            .execute(UpdateMusicGroupCommand::new(
                1,
                7,
                Some("The Renamed".to_owned()),
                FieldUpdate::Absent,
            ))
            .await;

        // Assert
        assert!(matches!(
            result,
            Err(UpdateMusicGroupError::NameAlreadyExists)
        ));
        Ok(())
    }

    #[tokio::test]
    async fn update_music_group_empty_name_returns_invalid_name() -> Result<(), Box<dyn Error>> {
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
        let mut groups = MockMusicGroupRepository::new();
        let stored = group(7, "The Group", None)?;
        groups.expect_search().times(1).return_once(move |_| {
            let found = stored.clone();
            Box::pin(async move { Ok(vec![found]) })
        });
        let harness = (move |users: MockUserRepository,
                             groups: MockMusicGroupRepository|
              -> GalleryFactoryHarness {
            let unit_of_work = TestUnitOfWork {
                music_groups: groups,
                users,
                ..TestUnitOfWork::default()
            };
            GalleryFactoryHarness::new(unit_of_work)
        })(users, groups);
        let use_case: UseCase = UpdateMusicGroup::new(Arc::clone(&harness.factory));

        // Act
        let result = use_case
            .execute(UpdateMusicGroupCommand::new(
                1,
                7,
                Some("  ".to_owned()),
                FieldUpdate::Absent,
            ))
            .await;

        // Assert
        assert!(matches!(result, Err(UpdateMusicGroupError::InvalidName)));
        Ok(())
    }

    #[tokio::test]
    async fn update_music_group_default_group_returns_conflict() -> Result<(), Box<dyn Error>> {
        // Arrange: group 0 is protected by its update trigger.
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
        let mut groups = MockMusicGroupRepository::new();
        let stored = group(0, "Unknown", None)?;
        groups.expect_search().times(1).return_once(move |_| {
            let found = stored.clone();
            Box::pin(async move { Ok(vec![found]) })
        });
        groups
            .expect_search()
            .times(1)
            .returning(|_| Box::pin(async { Ok(Vec::new()) }));
        groups
            .expect_save()
            .times(1)
            .returning(|_| Box::pin(async { Err(RepositoryError::Conflict) }));
        let harness = (move |users: MockUserRepository,
                             groups: MockMusicGroupRepository|
              -> GalleryFactoryHarness {
            let unit_of_work = TestUnitOfWork {
                music_groups: groups,
                users,
                ..TestUnitOfWork::default()
            };
            GalleryFactoryHarness::new(unit_of_work)
        })(users, groups);
        let use_case: UseCase = UpdateMusicGroup::new(Arc::clone(&harness.factory));

        // Act
        let result = use_case
            .execute(UpdateMusicGroupCommand::new(
                1,
                0,
                Some("Renamed".to_owned()),
                FieldUpdate::Absent,
            ))
            .await;

        // Assert
        assert!(matches!(result, Err(UpdateMusicGroupError::Conflict)));
        assert!(harness.rolled_back.load(Ordering::SeqCst));
        Ok(())
    }

    #[tokio::test]
    async fn update_music_group_integrity_violation_returns_conflict() -> Result<(), Box<dyn Error>>
    {
        // Arrange: group 0 is protected by its update trigger.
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
        let mut groups = MockMusicGroupRepository::new();
        let stored = group(0, "Unknown", None)?;
        groups.expect_search().times(1).return_once(move |_| {
            let found = stored.clone();
            Box::pin(async move { Ok(vec![found]) })
        });
        groups
            .expect_search()
            .times(1)
            .returning(|_| Box::pin(async { Ok(Vec::new()) }));
        groups
            .expect_save()
            .times(1)
            .returning(|_| Box::pin(async { Err(RepositoryError::DataIntegrityViolation) }));
        let harness = (move |users: MockUserRepository,
                             groups: MockMusicGroupRepository|
              -> GalleryFactoryHarness {
            let unit_of_work = TestUnitOfWork {
                music_groups: groups,
                users,
                ..TestUnitOfWork::default()
            };
            GalleryFactoryHarness::new(unit_of_work)
        })(users, groups);
        let use_case: UseCase = UpdateMusicGroup::new(Arc::clone(&harness.factory));

        // Act
        let result = use_case
            .execute(UpdateMusicGroupCommand::new(
                1,
                0,
                Some("Renamed".to_owned()),
                FieldUpdate::Absent,
            ))
            .await;

        // Assert
        assert!(matches!(result, Err(UpdateMusicGroupError::Conflict)));
        assert!(harness.rolled_back.load(Ordering::SeqCst));
        Ok(())
    }

    #[tokio::test]
    async fn update_music_group_unknown_group_returns_no_such_group() -> Result<(), Box<dyn Error>>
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
        let mut groups = MockMusicGroupRepository::new();
        groups
            .expect_search()
            .times(1)
            .returning(|_| Box::pin(async { Ok(Vec::new()) }));
        let harness = (move |users: MockUserRepository,
                             groups: MockMusicGroupRepository|
              -> GalleryFactoryHarness {
            let unit_of_work = TestUnitOfWork {
                music_groups: groups,
                users,
                ..TestUnitOfWork::default()
            };
            GalleryFactoryHarness::new(unit_of_work)
        })(users, groups);
        let use_case: UseCase = UpdateMusicGroup::new(Arc::clone(&harness.factory));

        // Act
        let result = use_case
            .execute(UpdateMusicGroupCommand::new(
                1,
                404,
                None,
                FieldUpdate::Absent,
            ))
            .await;

        // Assert
        assert!(matches!(result, Err(UpdateMusicGroupError::NoSuchGroup)));
        Ok(())
    }
    #[tokio::test]
    async fn update_music_group_unknown_caller_returns_no_such_caller() -> Result<(), Box<dyn Error>>
    {
        // Arrange
        let mut users = MockUserRepository::new();
        users
            .expect_search()
            .times(1)
            .returning(|_| Box::pin(async { Ok(Vec::new()) }));
        let harness = (move |users: MockUserRepository,
                             groups: MockMusicGroupRepository|
              -> GalleryFactoryHarness {
            let unit_of_work = TestUnitOfWork {
                music_groups: groups,
                users,
                ..TestUnitOfWork::default()
            };
            GalleryFactoryHarness::new(unit_of_work)
        })(users, MockMusicGroupRepository::new());
        let use_case: UseCase = UpdateMusicGroup::new(Arc::clone(&harness.factory));

        // Act
        let result = use_case
            .execute(UpdateMusicGroupCommand::new(
                999,
                7,
                None,
                FieldUpdate::Absent,
            ))
            .await;

        // Assert
        assert!(matches!(result, Err(UpdateMusicGroupError::NoSuchCaller)));
        Ok(())
    }

    #[tokio::test]
    async fn update_music_group_commit_failure_returns_unknown() -> Result<(), Box<dyn Error>> {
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
        let mut groups = MockMusicGroupRepository::new();
        let stored = group(7, "The Group", None)?;
        groups.expect_search().times(1).return_once(move |_| {
            let found = stored.clone();
            Box::pin(async move { Ok(vec![found]) })
        });
        let saved = group(7, "The Group", None)?;
        groups.expect_save().times(1).return_once(move |_| {
            let updated = saved.clone();
            Box::pin(async move { Ok(updated) })
        });
        let harness = (move |users: MockUserRepository,
                             groups: MockMusicGroupRepository|
              -> GalleryFactoryHarness {
            let unit_of_work = TestUnitOfWork {
                music_groups: groups,
                users,
                ..TestUnitOfWork::default()
            };
            GalleryFactoryHarness::new(unit_of_work)
        })(users, groups);
        harness.commit_fails.store(true, Ordering::SeqCst);
        let use_case: UseCase = UpdateMusicGroup::new(Arc::clone(&harness.factory));

        // Act
        let result = use_case
            .execute(UpdateMusicGroupCommand::new(
                1,
                7,
                None,
                FieldUpdate::Absent,
            ))
            .await;

        // Assert
        assert!(matches!(result, Err(UpdateMusicGroupError::Unknown(_))));
        assert!(harness.committed.load(Ordering::SeqCst));
        Ok(())
    }
}
