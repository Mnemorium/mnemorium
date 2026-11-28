//! The `UpdateUser` use case.

use crate::application::authorization::authorize;
use crate::application::{OwnerScope, prune_playlists_for};
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use tracing::info;

use crate::application::port::{
    UpdateUserCommand, UpdateUserError, UpdateUserResponse, UpdateUserUseCase,
};
use crate::domain::model::{Action, ResourceKind, ResourceRef, Role};
use crate::domain::port::{
    IdentityUnitOfWork, LibraryUnitOfWork, RepositoryError, UnitOfWork as _, UnitOfWorkFactory,
    UserFilter, UserRepository as _, UserUnitOfWork,
};
use crate::domain::service::{UsernamePolicy, UsernamePolicyError};

pub(crate) struct UpdateUser<F> {
    unit_of_work_factory: Arc<F>,
}

impl<F: UnitOfWorkFactory> UpdateUser<F> {
    #[must_use]
    pub(crate) fn new(unit_of_work_factory: Arc<F>) -> Self {
        Self {
            unit_of_work_factory,
        }
    }
}

impl<F> UpdateUserUseCase for UpdateUser<F>
where
    F: UnitOfWorkFactory,
    F::Uow: IdentityUnitOfWork + LibraryUnitOfWork + UserUnitOfWork,
{
    fn execute<'future>(
        &'future self,
        command: UpdateUserCommand,
    ) -> Pin<Box<dyn Future<Output = Result<UpdateUserResponse, UpdateUserError>> + Send + 'future>>
    {
        let unit_of_work_factory = Arc::clone(&self.unit_of_work_factory);

        Box::pin(async move {
            let mut unit_of_work = unit_of_work_factory
                .begin_write()
                .await
                .map_err(|error| UpdateUserError::Unknown(error.into()))?;

            let result = async {
                let caller = unit_of_work
                    .users()
                    .search(&UserFilter {
                        id: Some(command.caller_id()),
                        ..UserFilter::default()
                    })
                    .await
                    .map_err(|error| UpdateUserError::Unknown(error.into()))?
                    .into_iter()
                    .next()
                    .ok_or(UpdateUserError::NoSuchCaller)?;

                let mut user = unit_of_work
                    .users()
                    .search(&UserFilter {
                        id: Some(command.user_id()),
                        ..UserFilter::default()
                    })
                    .await
                    .map_err(|error| UpdateUserError::Unknown(error.into()))?
                    .into_iter()
                    .next()
                    .ok_or(UpdateUserError::NoSuchUser)?;

                if user.id() == 0 {
                    let changes_identity = command.role().is_some() || command.username().is_some();
                    if caller.id() != 0 || changes_identity {
                        return Err(UpdateUserError::TargetNotModifiable);
                    }
                }
                if user.role() == Role::Admin && !caller.is_root_admin() && caller.id() != user.id()
                {
                    return Err(UpdateUserError::TargetNotModifiable);
                }
                authorize(
                    &mut unit_of_work.resources(),
                    &caller,
                    ResourceRef::new(ResourceKind::User, user.id()),
                    Action::EditMetadata,
                    None,
                )
                .await
                .map_err(|_| UpdateUserError::NotAdmin)?;
                if command.role().is_some() {
                    authorize(
                        &mut unit_of_work.resources(),
                        &caller,
                        ResourceRef::new(ResourceKind::User, user.id()),
                        Action::ChangeRole,
                        None,
                    )
                    .await
                    .map_err(|_| UpdateUserError::RoleChangeForbidden)?;
                }

                if let Some(username) = command.username().map(str::to_owned) {
                    UsernamePolicy::validate(&username).map_err(|error| match error {
                        UsernamePolicyError::TooShort
                        | UsernamePolicyError::TooLong
                        | UsernamePolicyError::ContainsNul
                        | UsernamePolicyError::ContainsWhitespace => {
                            UpdateUserError::InvalidUsername
                        }
                    })?;
                    user.set_username(username);
                }
                if let Some(email) = command.email().map(str::to_owned) {
                    user.set_email(Some(email))
                        .map_err(|_| UpdateUserError::InvalidEmail)?;
                }
                let role_changed = command.role().filter(|role| *role != user.role());
                if let Some(role) = role_changed {
                    user.set_role(role);
                }

                if command.username().is_some() {
                    let collisions = unit_of_work
                        .users()
                        .search(&UserFilter {
                            username: Some(user.username().to_owned()),
                            ..UserFilter::default()
                        })
                        .await
                        .map_err(|error| UpdateUserError::Unknown(error.into()))?;
                    if collisions
                        .iter()
                        .any(|collision| collision.id() != user.id())
                    {
                        return Err(UpdateUserError::UsernameAlreadyExists);
                    }
                }
                if command.email().is_some()
                    && let Some(email_address) = user.email()
                {
                    let collisions = unit_of_work
                        .users()
                        .search(&UserFilter {
                            email: Some(email_address.to_owned()),
                            ..UserFilter::default()
                        })
                        .await
                        .map_err(|error| UpdateUserError::Unknown(error.into()))?;
                    if collisions
                        .iter()
                        .any(|collision| collision.id() != user.id())
                    {
                        return Err(UpdateUserError::EmailAlreadyExists);
                    }
                }

                let updated_user =
                    unit_of_work
                        .users()
                        .save(user)
                        .await
                        .map_err(|error| match error {
                            RepositoryError::AlreadyExist => UpdateUserError::UserAlreadyExists,
                            RepositoryError::Conflict
                            | RepositoryError::DataIntegrityViolation
                            | RepositoryError::ConcurrencyConflict
                            | RepositoryError::OperationFailed
                            | RepositoryError::Timeout
                            | RepositoryError::Unavailable
                            | RepositoryError::Unknown(_) => UpdateUserError::Unknown(error.into()),
                        })?;

                if role_changed.is_some() {
                    prune_playlists_for(&mut unit_of_work, OwnerScope::User(updated_user.id()))
                        .await
                        .map_err(|error| UpdateUserError::Unknown(anyhow::Error::new(error)))?;
                }

                Ok(UpdateUserResponse::new(
                    updated_user.id(),
                    updated_user.username().to_owned(),
                    updated_user.email().map(str::to_owned),
                    updated_user.role(),
                ))
            }
            .await;

            match result {
                Ok(value) => {
                    unit_of_work
                        .commit()
                        .await
                        .map_err(|error| UpdateUserError::Unknown(error.into()))?;
                    info!(
                        target: "security",
                        event = "user_admin",
                        actor = command.caller_id(),
                        action = %"update",
                        target = %"user",
                        "changed a user-administration object"
                    );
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
    use crate::domain::model::{Role, User, UserError};

    use crate::domain::port::{MockMusicPlaylistRepository, MockUserRepository};

    use crate::test_helpers::*;
    use std::error::Error;
    use std::sync::atomic::{AtomicBool, Ordering};

    type UseCase = UpdateUser<TestFactory>;

    struct Harness {
        committed: Arc<AtomicBool>,
        rolled_back: Arc<AtomicBool>,
        use_case: UseCase,
    }

    fn user(id: i64, username: &str, email: Option<&str>, role: Role) -> Result<User, UserError> {
        User::try_new(id, username.to_owned(), email.map(str::to_owned), id, role)
    }

    fn command(
        caller_id: i64,
        user_id: i64,
        username: Option<&str>,
        email: Option<&str>,
        role: Option<Role>,
    ) -> UpdateUserCommand {
        UpdateUserCommand::new(
            caller_id,
            user_id,
            username.map(str::to_owned),
            email.map(str::to_owned),
            role,
        )
    }

    #[tokio::test]
    async fn update_user_admin_updates_own_username_and_email_succeeds()
    -> Result<(), Box<dyn Error>> {
        // Arrange
        let harness = {
            let setup: Box<dyn FnOnce(&mut MockUserRepository) -> Result<(), Box<dyn Error>>> =
                Box::new(|user_repository| {
                    (move |user_repository: &mut MockUserRepository,
                           caller: User,
                           target: Result<User, UserError>|
                          -> Result<(), Box<dyn Error>> {
                        let fetched = target?;
                        let caller_id = caller.id();
                        let fetched_id = fetched.id();
                        user_repository
                            .expect_search()
                            .times(2)
                            .withf(move |filter| {
                                filter.id == Some(caller_id) || filter.id == Some(fetched_id)
                            })
                            .returning(move |filter| {
                                if filter.id == Some(fetched.id()) {
                                    let found = fetched.clone();
                                    Box::pin(async move { Ok(vec![found]) })
                                } else {
                                    let found = caller.clone();
                                    Box::pin(async move { Ok(vec![found]) })
                                }
                            });
                        Ok(())
                    })(
                        user_repository,
                        user(7, "admin", None, Role::Admin)?,
                        user(7, "admin", Some("old@example.com"), Role::Admin),
                    )?;
                    (move |user_repository: &mut MockUserRepository| {
                        user_repository
                            .expect_search()
                            .times(1)
                            .returning(|_| Box::pin(async { Ok(Vec::new()) }));
                    })(user_repository);
                    (move |user_repository: &mut MockUserRepository| {
                        user_repository
                            .expect_search()
                            .times(1)
                            .returning(|_| Box::pin(async { Ok(Vec::new()) }));
                    })(user_repository);
                    Ok(())
                });
            (move || -> Result<Harness, Box<dyn Error>> {
                let mut user_repository = MockUserRepository::new();
                setup(&mut user_repository)?;
                user_repository
                    .expect_save()
                    .times(1)
                    .returning(|user| Box::pin(async move { Ok(user) }));

                let unit_of_work = TestUnitOfWork {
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
                    users: user_repository,
                    ..TestUnitOfWork::default()
                };
                let committed = Arc::clone(&unit_of_work.committed);
                let rolled_back = Arc::clone(&unit_of_work.rolled_back);
                let factory = TestFactory::new(unit_of_work);
                Ok(Harness {
                    use_case: UpdateUser::new(Arc::new(factory)),
                    committed,
                    rolled_back,
                })
            })()
        }?;
        let command = command(7, 7, Some("renamed-admin"), Some("new@example.com"), None);

        // Act
        let response = harness.use_case.execute(command).await?;

        // Assert
        assert_eq!(response.username(), "renamed-admin");
        assert_eq!(response.email(), Some("new@example.com"));
        assert_eq!(response.role(), Role::Admin);
        assert!(harness.committed.load(Ordering::SeqCst));
        Ok(())
    }

    #[tokio::test]
    async fn update_user_root_changes_role_other_admin_succeeds() -> Result<(), Box<dyn Error>> {
        // Arrange
        let harness = {
            let setup: Box<dyn FnOnce(&mut MockUserRepository) -> Result<(), Box<dyn Error>>> =
                Box::new(|user_repository| {
                    (move |user_repository: &mut MockUserRepository,
                           caller: User,
                           target: Result<User, UserError>|
                          -> Result<(), Box<dyn Error>> {
                        let fetched = target?;
                        let caller_id = caller.id();
                        let fetched_id = fetched.id();
                        user_repository
                            .expect_search()
                            .times(3)
                            .withf(move |filter| {
                                filter.id == Some(caller_id) || filter.id == Some(fetched_id)
                            })
                            .returning(move |filter| {
                                if filter.id == Some(fetched.id()) {
                                    let found = fetched.clone();
                                    Box::pin(async move { Ok(vec![found]) })
                                } else {
                                    let found = caller.clone();
                                    Box::pin(async move { Ok(vec![found]) })
                                }
                            });
                        Ok(())
                    })(
                        user_repository,
                        user(0, "root", None, Role::Admin)?,
                        user(8, "fellow-admin", None, Role::Admin),
                    )
                });
            (move || -> Result<Harness, Box<dyn Error>> {
                let mut user_repository = MockUserRepository::new();
                setup(&mut user_repository)?;
                user_repository
                    .expect_save()
                    .times(1)
                    .returning(|user| Box::pin(async move { Ok(user) }));

                let unit_of_work = TestUnitOfWork {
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
                    users: user_repository,
                    ..TestUnitOfWork::default()
                };
                let committed = Arc::clone(&unit_of_work.committed);
                let rolled_back = Arc::clone(&unit_of_work.rolled_back);
                let factory = TestFactory::new(unit_of_work);
                Ok(Harness {
                    use_case: UpdateUser::new(Arc::new(factory)),
                    committed,
                    rolled_back,
                })
            })()
        }?;
        let command = command(0, 8, None, None, Some(Role::Standard));

        // Act
        let response = harness.use_case.execute(command).await?;

        // Assert
        assert_eq!(response.role(), Role::Standard);
        assert!(harness.committed.load(Ordering::SeqCst));
        Ok(())
    }
    #[tokio::test]
    async fn update_user_target_root_admin_returns_target_not_modifiable()
    -> Result<(), Box<dyn Error>> {
        // Arrange
        let harness = {
            let setup: Box<dyn FnOnce(&mut MockUserRepository) -> Result<(), Box<dyn Error>>> =
                Box::new(|user_repository| {
                    (move |user_repository: &mut MockUserRepository,
                           caller: User,
                           target: Result<User, UserError>|
                          -> Result<(), Box<dyn Error>> {
                        let fetched = target?;
                        let caller_id = caller.id();
                        let fetched_id = fetched.id();
                        user_repository
                            .expect_search()
                            .times(2)
                            .withf(move |filter| {
                                filter.id == Some(caller_id) || filter.id == Some(fetched_id)
                            })
                            .returning(move |filter| {
                                if filter.id == Some(fetched.id()) {
                                    let found = fetched.clone();
                                    Box::pin(async move { Ok(vec![found]) })
                                } else {
                                    let found = caller.clone();
                                    Box::pin(async move { Ok(vec![found]) })
                                }
                            });
                        Ok(())
                    })(
                        user_repository,
                        user(0, "root", None, Role::Admin)?,
                        user(0, "root", None, Role::Admin),
                    )
                });
            (move || -> Result<Harness, Box<dyn Error>> {
                let mut user_repository = MockUserRepository::new();
                setup(&mut user_repository)?;

                let unit_of_work = TestUnitOfWork {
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
                    users: user_repository,
                    ..TestUnitOfWork::default()
                };
                let committed = Arc::clone(&unit_of_work.committed);
                let rolled_back = Arc::clone(&unit_of_work.rolled_back);
                let factory = TestFactory::new(unit_of_work);

                Ok(Harness {
                    use_case: UpdateUser::new(Arc::new(factory)),
                    committed,
                    rolled_back,
                })
            })()
        }?;
        let command = command(0, 0, Some("renamed-root"), None, None);

        // Act
        let result = harness.use_case.execute(command).await;

        // Assert
        assert!(matches!(result, Err(UpdateUserError::TargetNotModifiable)));
        assert!(harness.rolled_back.load(Ordering::SeqCst));
        Ok(())
    }
    #[tokio::test]
    async fn update_user_non_root_admin_updates_another_admin_returns_target_not_modifiable()
    -> Result<(), Box<dyn Error>> {
        // Arrange
        let harness = {
            let setup: Box<dyn FnOnce(&mut MockUserRepository) -> Result<(), Box<dyn Error>>> =
                Box::new(|user_repository| {
                    (move |user_repository: &mut MockUserRepository,
                           caller: User,
                           target: Result<User, UserError>|
                          -> Result<(), Box<dyn Error>> {
                        let fetched = target?;
                        let caller_id = caller.id();
                        let fetched_id = fetched.id();
                        user_repository
                            .expect_search()
                            .times(2)
                            .withf(move |filter| {
                                filter.id == Some(caller_id) || filter.id == Some(fetched_id)
                            })
                            .returning(move |filter| {
                                if filter.id == Some(fetched.id()) {
                                    let found = fetched.clone();
                                    Box::pin(async move { Ok(vec![found]) })
                                } else {
                                    let found = caller.clone();
                                    Box::pin(async move { Ok(vec![found]) })
                                }
                            });
                        Ok(())
                    })(
                        user_repository,
                        user(7, "admin", None, Role::Admin)?,
                        user(8, "fellow-admin", None, Role::Admin),
                    )
                });
            (move || -> Result<Harness, Box<dyn Error>> {
                let mut user_repository = MockUserRepository::new();
                setup(&mut user_repository)?;

                let unit_of_work = TestUnitOfWork {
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
                    users: user_repository,
                    ..TestUnitOfWork::default()
                };
                let committed = Arc::clone(&unit_of_work.committed);
                let rolled_back = Arc::clone(&unit_of_work.rolled_back);
                let factory = TestFactory::new(unit_of_work);

                Ok(Harness {
                    use_case: UpdateUser::new(Arc::new(factory)),
                    committed,
                    rolled_back,
                })
            })()
        }?;
        let command = command(7, 8, Some("renamed"), None, None);

        // Act
        let result = harness.use_case.execute(command).await;

        // Assert: only the root administers Admin accounts.
        assert!(matches!(result, Err(UpdateUserError::TargetNotModifiable)));
        assert!(harness.rolled_back.load(Ordering::SeqCst));
        Ok(())
    }

    // proves: SCN-USER-024-A — Security
    #[tokio::test]
    async fn update_user_non_root_admin_changes_role_returns_role_change_forbidden()
    -> Result<(), Box<dyn Error>> {
        // Arrange
        let harness = {
            let setup: Box<dyn FnOnce(&mut MockUserRepository) -> Result<(), Box<dyn Error>>> =
                Box::new(|user_repository| {
                    (move |user_repository: &mut MockUserRepository,
                           caller: User,
                           target: Result<User, UserError>|
                          -> Result<(), Box<dyn Error>> {
                        let fetched = target?;
                        let caller_id = caller.id();
                        let fetched_id = fetched.id();
                        user_repository
                            .expect_search()
                            .times(2)
                            .withf(move |filter| {
                                filter.id == Some(caller_id) || filter.id == Some(fetched_id)
                            })
                            .returning(move |filter| {
                                if filter.id == Some(fetched.id()) {
                                    let found = fetched.clone();
                                    Box::pin(async move { Ok(vec![found]) })
                                } else {
                                    let found = caller.clone();
                                    Box::pin(async move { Ok(vec![found]) })
                                }
                            });
                        Ok(())
                    })(
                        user_repository,
                        user(7, "admin", None, Role::Admin)?,
                        user(2, "brad", None, Role::Standard),
                    )
                });
            (move || -> Result<Harness, Box<dyn Error>> {
                let mut user_repository = MockUserRepository::new();
                setup(&mut user_repository)?;

                let unit_of_work = TestUnitOfWork {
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
                    users: user_repository,
                    ..TestUnitOfWork::default()
                };
                let committed = Arc::clone(&unit_of_work.committed);
                let rolled_back = Arc::clone(&unit_of_work.rolled_back);
                let factory = TestFactory::new(unit_of_work);

                Ok(Harness {
                    use_case: UpdateUser::new(Arc::new(factory)),
                    committed,
                    rolled_back,
                })
            })()
        }?;
        let command = command(7, 2, None, None, Some(Role::Standard));

        // Act
        let result = harness.use_case.execute(command).await;

        // Assert
        assert!(matches!(result, Err(UpdateUserError::RoleChangeForbidden)));
        assert!(harness.rolled_back.load(Ordering::SeqCst));
        Ok(())
    }

    #[tokio::test]
    async fn update_user_unknown_caller_returns_no_such_caller() -> Result<(), Box<dyn Error>> {
        // Arrange
        let harness = {
            let setup: Box<dyn FnOnce(&mut MockUserRepository) -> Result<(), Box<dyn Error>>> =
                Box::new(|user_repository| {
                    user_repository
                        .expect_search()
                        .times(1)
                        .returning(|_| Box::pin(async { Ok(Vec::new()) }));
                    Ok(())
                });
            (move || -> Result<Harness, Box<dyn Error>> {
                let mut user_repository = MockUserRepository::new();
                setup(&mut user_repository)?;

                let unit_of_work = TestUnitOfWork {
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
                    users: user_repository,
                    ..TestUnitOfWork::default()
                };
                let committed = Arc::clone(&unit_of_work.committed);
                let rolled_back = Arc::clone(&unit_of_work.rolled_back);
                let factory = TestFactory::new(unit_of_work);

                Ok(Harness {
                    use_case: UpdateUser::new(Arc::new(factory)),
                    committed,
                    rolled_back,
                })
            })()
        }?;
        let command = command(999, 2, None, None, None);

        // Act
        let result = harness.use_case.execute(command).await;

        // Assert
        assert!(matches!(result, Err(UpdateUserError::NoSuchCaller)));
        assert!(harness.rolled_back.load(Ordering::SeqCst));
        Ok(())
    }

    #[tokio::test]
    async fn update_user_unknown_target_returns_no_such_user() -> Result<(), Box<dyn Error>> {
        // Arrange
        let harness = {
            let setup: Box<dyn FnOnce(&mut MockUserRepository) -> Result<(), Box<dyn Error>>> =
                Box::new(|user_repository| {
                    let admin = user(1, "admin", None, Role::Admin)?;
                    user_repository
                        .expect_search()
                        .times(1)
                        .withf(|filter| filter.id == Some(1))
                        .return_once(move |_| {
                            let found = admin;
                            Box::pin(async move { Ok(vec![found]) })
                        });
                    user_repository
                        .expect_search()
                        .times(1)
                        .withf(|filter| filter.id == Some(2))
                        .return_once(|_| Box::pin(async { Ok(Vec::new()) }));
                    Ok(())
                });
            (move || -> Result<Harness, Box<dyn Error>> {
                let mut user_repository = MockUserRepository::new();
                setup(&mut user_repository)?;

                let unit_of_work = TestUnitOfWork {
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
                    users: user_repository,
                    ..TestUnitOfWork::default()
                };
                let committed = Arc::clone(&unit_of_work.committed);
                let rolled_back = Arc::clone(&unit_of_work.rolled_back);
                let factory = TestFactory::new(unit_of_work);

                Ok(Harness {
                    use_case: UpdateUser::new(Arc::new(factory)),
                    committed,
                    rolled_back,
                })
            })()
        }?;
        let command = command(1, 2, Some("renamed"), None, None);

        // Act
        let result = harness.use_case.execute(command).await;

        // Assert
        assert!(matches!(result, Err(UpdateUserError::NoSuchUser)));
        assert!(harness.rolled_back.load(Ordering::SeqCst));
        Ok(())
    }

    #[tokio::test]
    async fn update_user_short_username_returns_invalid_username() -> Result<(), Box<dyn Error>> {
        // Arrange
        let harness = {
            let setup: Box<dyn FnOnce(&mut MockUserRepository) -> Result<(), Box<dyn Error>>> =
                Box::new(|user_repository| {
                    (move |user_repository: &mut MockUserRepository,
                           caller: User,
                           target: Result<User, UserError>|
                          -> Result<(), Box<dyn Error>> {
                        let fetched = target?;
                        let caller_id = caller.id();
                        let fetched_id = fetched.id();
                        user_repository
                            .expect_search()
                            .times(2)
                            .withf(move |filter| {
                                filter.id == Some(caller_id) || filter.id == Some(fetched_id)
                            })
                            .returning(move |filter| {
                                if filter.id == Some(fetched.id()) {
                                    let found = fetched.clone();
                                    Box::pin(async move { Ok(vec![found]) })
                                } else {
                                    let found = caller.clone();
                                    Box::pin(async move { Ok(vec![found]) })
                                }
                            });
                        Ok(())
                    })(
                        user_repository,
                        user(0, "root", None, Role::Admin)?,
                        user(2, "brad", None, Role::Standard),
                    )
                });
            (move || -> Result<Harness, Box<dyn Error>> {
                let mut user_repository = MockUserRepository::new();
                setup(&mut user_repository)?;

                let unit_of_work = TestUnitOfWork {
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
                    users: user_repository,
                    ..TestUnitOfWork::default()
                };
                let committed = Arc::clone(&unit_of_work.committed);
                let rolled_back = Arc::clone(&unit_of_work.rolled_back);
                let factory = TestFactory::new(unit_of_work);

                Ok(Harness {
                    use_case: UpdateUser::new(Arc::new(factory)),
                    committed,
                    rolled_back,
                })
            })()
        }?;
        let command = command(0, 2, Some("ap"), None, None);

        // Act
        let result = harness.use_case.execute(command).await;

        // Assert
        assert!(matches!(result, Err(UpdateUserError::InvalidUsername)));
        assert!(harness.rolled_back.load(Ordering::SeqCst));
        Ok(())
    }

    #[tokio::test]
    async fn update_user_invalid_email_returns_invalid_email() -> Result<(), Box<dyn Error>> {
        // Arrange
        let harness = {
            let setup: Box<dyn FnOnce(&mut MockUserRepository) -> Result<(), Box<dyn Error>>> =
                Box::new(|user_repository| {
                    (move |user_repository: &mut MockUserRepository,
                           caller: User,
                           target: Result<User, UserError>|
                          -> Result<(), Box<dyn Error>> {
                        let fetched = target?;
                        let caller_id = caller.id();
                        let fetched_id = fetched.id();
                        user_repository
                            .expect_search()
                            .times(2)
                            .withf(move |filter| {
                                filter.id == Some(caller_id) || filter.id == Some(fetched_id)
                            })
                            .returning(move |filter| {
                                if filter.id == Some(fetched.id()) {
                                    let found = fetched.clone();
                                    Box::pin(async move { Ok(vec![found]) })
                                } else {
                                    let found = caller.clone();
                                    Box::pin(async move { Ok(vec![found]) })
                                }
                            });
                        Ok(())
                    })(
                        user_repository,
                        user(0, "root", None, Role::Admin)?,
                        user(2, "brad", None, Role::Standard),
                    )
                });
            (move || -> Result<Harness, Box<dyn Error>> {
                let mut user_repository = MockUserRepository::new();
                setup(&mut user_repository)?;

                let unit_of_work = TestUnitOfWork {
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
                    users: user_repository,
                    ..TestUnitOfWork::default()
                };
                let committed = Arc::clone(&unit_of_work.committed);
                let rolled_back = Arc::clone(&unit_of_work.rolled_back);
                let factory = TestFactory::new(unit_of_work);

                Ok(Harness {
                    use_case: UpdateUser::new(Arc::new(factory)),
                    committed,
                    rolled_back,
                })
            })()
        }?;
        let command = command(0, 2, None, Some("not-an-email"), None);

        // Act
        let result = harness.use_case.execute(command).await;

        // Assert
        assert!(matches!(result, Err(UpdateUserError::InvalidEmail)));
        assert!(harness.rolled_back.load(Ordering::SeqCst));
        Ok(())
    }

    #[tokio::test]
    async fn update_user_search_failure_returns_unknown() -> Result<(), Box<dyn Error>> {
        // Arrange
        let harness = {
            let setup: Box<dyn FnOnce(&mut MockUserRepository) -> Result<(), Box<dyn Error>>> =
                Box::new(|user_repository| {
                    user_repository
                        .expect_search()
                        .times(1)
                        .returning(|_| Box::pin(async { Err(RepositoryError::OperationFailed) }));
                    Ok(())
                });
            (move || -> Result<Harness, Box<dyn Error>> {
                let mut user_repository = MockUserRepository::new();
                setup(&mut user_repository)?;

                let unit_of_work = TestUnitOfWork {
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
                    users: user_repository,
                    ..TestUnitOfWork::default()
                };
                let committed = Arc::clone(&unit_of_work.committed);
                let rolled_back = Arc::clone(&unit_of_work.rolled_back);
                let factory = TestFactory::new(unit_of_work);

                Ok(Harness {
                    use_case: UpdateUser::new(Arc::new(factory)),
                    committed,
                    rolled_back,
                })
            })()
        }?;
        let command = command(1, 2, None, None, None);

        // Act
        let result = harness.use_case.execute(command).await;

        // Assert
        assert!(matches!(result, Err(UpdateUserError::Unknown(_))));
        assert!(harness.rolled_back.load(Ordering::SeqCst));
        Ok(())
    }

    #[tokio::test]
    async fn update_user_save_failure_returns_unknown() -> Result<(), Box<dyn Error>> {
        // Arrange
        let mut user_repository = MockUserRepository::new();
        (move |user_repository: &mut MockUserRepository,
               caller: User,
               target: Result<User, UserError>|
              -> Result<(), Box<dyn Error>> {
            let fetched = target?;
            let caller_id = caller.id();
            let fetched_id = fetched.id();
            user_repository
                .expect_search()
                .times(2)
                .withf(move |filter| filter.id == Some(caller_id) || filter.id == Some(fetched_id))
                .returning(move |filter| {
                    if filter.id == Some(fetched.id()) {
                        let found = fetched.clone();
                        Box::pin(async move { Ok(vec![found]) })
                    } else {
                        let found = caller.clone();
                        Box::pin(async move { Ok(vec![found]) })
                    }
                });
            Ok(())
        })(
            &mut user_repository,
            user(0, "root", None, Role::Admin)?,
            user(2, "brad", None, Role::Standard),
        )?;
        (move |user_repository: &mut MockUserRepository| {
            user_repository
                .expect_search()
                .times(1)
                .returning(|_| Box::pin(async { Ok(Vec::new()) }));
        })(&mut user_repository);
        user_repository
            .expect_save()
            .times(1)
            .returning(|_| Box::pin(async { Err(RepositoryError::OperationFailed) }));

        let unit_of_work = TestUnitOfWork {
            users: user_repository,
            ..TestUnitOfWork::default()
        };
        let _committed = Arc::clone(&unit_of_work.committed);
        let rolled_back = Arc::clone(&unit_of_work.rolled_back);
        let factory = TestFactory::new(unit_of_work);
        let use_case: UseCase = UpdateUser::new(Arc::new(factory));
        let command = command(0, 2, Some("renamed"), None, None);

        // Act
        let result = use_case.execute(command).await;

        // Assert
        assert!(matches!(result, Err(UpdateUserError::Unknown(_))));
        assert!(rolled_back.load(Ordering::SeqCst));
        Ok(())
    }

    #[tokio::test]
    async fn update_user_rename_to_a_whitespace_username_returns_invalid_username()
    -> Result<(), Box<dyn Error>> {
        // Arrange
        let harness = {
            let setup: Box<dyn FnOnce(&mut MockUserRepository) -> Result<(), Box<dyn Error>>> =
                Box::new(|user_repository| {
                    (move |user_repository: &mut MockUserRepository,
                           caller: User,
                           target: Result<User, UserError>|
                          -> Result<(), Box<dyn Error>> {
                        let fetched = target?;
                        let caller_id = caller.id();
                        let fetched_id = fetched.id();
                        user_repository
                            .expect_search()
                            .times(2)
                            .withf(move |filter| {
                                filter.id == Some(caller_id) || filter.id == Some(fetched_id)
                            })
                            .returning(move |filter| {
                                if filter.id == Some(fetched.id()) {
                                    let found = fetched.clone();
                                    Box::pin(async move { Ok(vec![found]) })
                                } else {
                                    let found = caller.clone();
                                    Box::pin(async move { Ok(vec![found]) })
                                }
                            });
                        Ok(())
                    })(
                        user_repository,
                        user(0, "root", None, Role::Admin)?,
                        user(2, "brad", None, Role::Standard),
                    )
                });
            (move || -> Result<Harness, Box<dyn Error>> {
                let mut user_repository = MockUserRepository::new();
                setup(&mut user_repository)?;

                let unit_of_work = TestUnitOfWork {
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
                    users: user_repository,
                    ..TestUnitOfWork::default()
                };
                let committed = Arc::clone(&unit_of_work.committed);
                let rolled_back = Arc::clone(&unit_of_work.rolled_back);
                let factory = TestFactory::new(unit_of_work);

                Ok(Harness {
                    use_case: UpdateUser::new(Arc::new(factory)),
                    committed,
                    rolled_back,
                })
            })()
        }?;
        let command = command(0, 2, Some("Renamed Name"), None, None);

        // Act
        let result = harness.use_case.execute(command).await;

        // Assert
        assert!(matches!(result, Err(UpdateUserError::InvalidUsername)));
        assert!(harness.rolled_back.load(Ordering::SeqCst));
        Ok(())
    }

    #[tokio::test]
    async fn update_user_surrounding_whitespace_username_returns_invalid_username()
    -> Result<(), Box<dyn Error>> {
        // Arrange
        let harness = {
            let setup: Box<dyn FnOnce(&mut MockUserRepository) -> Result<(), Box<dyn Error>>> =
                Box::new(|user_repository| {
                    (move |user_repository: &mut MockUserRepository,
                           caller: User,
                           target: Result<User, UserError>|
                          -> Result<(), Box<dyn Error>> {
                        let fetched = target?;
                        let caller_id = caller.id();
                        let fetched_id = fetched.id();
                        user_repository
                            .expect_search()
                            .times(2)
                            .withf(move |filter| {
                                filter.id == Some(caller_id) || filter.id == Some(fetched_id)
                            })
                            .returning(move |filter| {
                                if filter.id == Some(fetched.id()) {
                                    let found = fetched.clone();
                                    Box::pin(async move { Ok(vec![found]) })
                                } else {
                                    let found = caller.clone();
                                    Box::pin(async move { Ok(vec![found]) })
                                }
                            });
                        Ok(())
                    })(
                        user_repository,
                        user(0, "root", None, Role::Admin)?,
                        user(2, "brad", None, Role::Standard),
                    )
                });
            (move || -> Result<Harness, Box<dyn Error>> {
                let mut user_repository = MockUserRepository::new();
                setup(&mut user_repository)?;

                let unit_of_work = TestUnitOfWork {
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
                    users: user_repository,
                    ..TestUnitOfWork::default()
                };
                let committed = Arc::clone(&unit_of_work.committed);
                let rolled_back = Arc::clone(&unit_of_work.rolled_back);
                let factory = TestFactory::new(unit_of_work);

                Ok(Harness {
                    use_case: UpdateUser::new(Arc::new(factory)),
                    committed,
                    rolled_back,
                })
            })()
        }?;
        let command = command(0, 2, Some(" renamed"), None, None);

        // Act
        let result = harness.use_case.execute(command).await;

        // Assert
        assert!(matches!(result, Err(UpdateUserError::InvalidUsername)));
        assert!(harness.rolled_back.load(Ordering::SeqCst));
        Ok(())
    }

    #[tokio::test]
    async fn update_user_too_long_username_returns_invalid_username() -> Result<(), Box<dyn Error>>
    {
        // Arrange
        let harness = {
            let setup: Box<dyn FnOnce(&mut MockUserRepository) -> Result<(), Box<dyn Error>>> =
                Box::new(|user_repository| {
                    (move |user_repository: &mut MockUserRepository,
                           caller: User,
                           target: Result<User, UserError>|
                          -> Result<(), Box<dyn Error>> {
                        let fetched = target?;
                        let caller_id = caller.id();
                        let fetched_id = fetched.id();
                        user_repository
                            .expect_search()
                            .times(2)
                            .withf(move |filter| {
                                filter.id == Some(caller_id) || filter.id == Some(fetched_id)
                            })
                            .returning(move |filter| {
                                if filter.id == Some(fetched.id()) {
                                    let found = fetched.clone();
                                    Box::pin(async move { Ok(vec![found]) })
                                } else {
                                    let found = caller.clone();
                                    Box::pin(async move { Ok(vec![found]) })
                                }
                            });
                        Ok(())
                    })(
                        user_repository,
                        user(0, "root", None, Role::Admin)?,
                        user(2, "brad", None, Role::Standard),
                    )
                });
            (move || -> Result<Harness, Box<dyn Error>> {
                let mut user_repository = MockUserRepository::new();
                setup(&mut user_repository)?;

                let unit_of_work = TestUnitOfWork {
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
                    users: user_repository,
                    ..TestUnitOfWork::default()
                };
                let committed = Arc::clone(&unit_of_work.committed);
                let rolled_back = Arc::clone(&unit_of_work.rolled_back);
                let factory = TestFactory::new(unit_of_work);

                Ok(Harness {
                    use_case: UpdateUser::new(Arc::new(factory)),
                    committed,
                    rolled_back,
                })
            })()
        }?;
        let username = "a".repeat(101);
        let command = command(0, 2, Some(&username), None, None);

        // Act
        let result = harness.use_case.execute(command).await;

        // Assert
        assert!(matches!(result, Err(UpdateUserError::InvalidUsername)));
        assert!(harness.rolled_back.load(Ordering::SeqCst));
        Ok(())
    }

    #[tokio::test]
    async fn update_user_duplicate_username_returns_username_already_exists()
    -> Result<(), Box<dyn Error>> {
        // Arrange
        let collision = user(1, "mallory", None, Role::Standard)?;
        let harness = {
            let setup: Box<dyn FnOnce(&mut MockUserRepository) -> Result<(), Box<dyn Error>>> =
                Box::new(move |user_repository| {
                    (move |user_repository: &mut MockUserRepository,
                           caller: User,
                           target: Result<User, UserError>|
                          -> Result<(), Box<dyn Error>> {
                        let fetched = target?;
                        let caller_id = caller.id();
                        let fetched_id = fetched.id();
                        user_repository
                            .expect_search()
                            .times(2)
                            .withf(move |filter| {
                                filter.id == Some(caller_id) || filter.id == Some(fetched_id)
                            })
                            .returning(move |filter| {
                                if filter.id == Some(fetched.id()) {
                                    let found = fetched.clone();
                                    Box::pin(async move { Ok(vec![found]) })
                                } else {
                                    let found = caller.clone();
                                    Box::pin(async move { Ok(vec![found]) })
                                }
                            });
                        Ok(())
                    })(
                        user_repository,
                        user(0, "root", None, Role::Admin)?,
                        user(2, "brad", None, Role::Standard),
                    )?;
                    user_repository
                        .expect_search()
                        .times(1)
                        .returning(move |_| {
                            let found = collision.clone();
                            Box::pin(async move { Ok(vec![found]) })
                        });
                    Ok(())
                });
            (move || -> Result<Harness, Box<dyn Error>> {
                let mut user_repository = MockUserRepository::new();
                setup(&mut user_repository)?;

                let unit_of_work = TestUnitOfWork {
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
                    users: user_repository,
                    ..TestUnitOfWork::default()
                };
                let committed = Arc::clone(&unit_of_work.committed);
                let rolled_back = Arc::clone(&unit_of_work.rolled_back);
                let factory = TestFactory::new(unit_of_work);

                Ok(Harness {
                    use_case: UpdateUser::new(Arc::new(factory)),
                    committed,
                    rolled_back,
                })
            })()
        }?;
        let command = command(0, 2, Some("mallory"), None, None);

        // Act
        let result = harness.use_case.execute(command).await;

        // Assert
        assert!(matches!(
            result,
            Err(UpdateUserError::UsernameAlreadyExists)
        ));
        assert!(harness.rolled_back.load(Ordering::SeqCst));
        Ok(())
    }

    #[tokio::test]
    async fn update_user_duplicate_email_returns_email_already_exists() -> Result<(), Box<dyn Error>>
    {
        // Arrange
        let collision = user(1, "nancy", Some("nancy@example.com"), Role::Standard)?;
        let harness = {
            let setup: Box<dyn FnOnce(&mut MockUserRepository) -> Result<(), Box<dyn Error>>> =
                Box::new(move |user_repository| {
                    (move |user_repository: &mut MockUserRepository,
                           caller: User,
                           target: Result<User, UserError>|
                          -> Result<(), Box<dyn Error>> {
                        let fetched = target?;
                        let caller_id = caller.id();
                        let fetched_id = fetched.id();
                        user_repository
                            .expect_search()
                            .times(2)
                            .withf(move |filter| {
                                filter.id == Some(caller_id) || filter.id == Some(fetched_id)
                            })
                            .returning(move |filter| {
                                if filter.id == Some(fetched.id()) {
                                    let found = fetched.clone();
                                    Box::pin(async move { Ok(vec![found]) })
                                } else {
                                    let found = caller.clone();
                                    Box::pin(async move { Ok(vec![found]) })
                                }
                            });
                        Ok(())
                    })(
                        user_repository,
                        user(0, "root", None, Role::Admin)?,
                        user(2, "brad", None, Role::Standard),
                    )?;
                    user_repository
                        .expect_search()
                        .times(1)
                        .returning(move |_| {
                            let found = collision.clone();
                            Box::pin(async move { Ok(vec![found]) })
                        });
                    Ok(())
                });
            (move || -> Result<Harness, Box<dyn Error>> {
                let mut user_repository = MockUserRepository::new();
                setup(&mut user_repository)?;

                let unit_of_work = TestUnitOfWork {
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
                    users: user_repository,
                    ..TestUnitOfWork::default()
                };
                let committed = Arc::clone(&unit_of_work.committed);
                let rolled_back = Arc::clone(&unit_of_work.rolled_back);
                let factory = TestFactory::new(unit_of_work);

                Ok(Harness {
                    use_case: UpdateUser::new(Arc::new(factory)),
                    committed,
                    rolled_back,
                })
            })()
        }?;
        let command = command(0, 2, None, Some("nancy@example.com"), None);

        // Act
        let result = harness.use_case.execute(command).await;

        // Assert
        assert!(matches!(result, Err(UpdateUserError::EmailAlreadyExists)));
        assert!(harness.rolled_back.load(Ordering::SeqCst));
        Ok(())
    }

    #[tokio::test]
    async fn update_user_keeping_own_username_succeeds() -> Result<(), Box<dyn Error>> {
        // Arrange
        let target = user(2, "brad", None, Role::Standard)?;
        let own = target.clone();
        let harness = {
            let setup: Box<dyn FnOnce(&mut MockUserRepository) -> Result<(), Box<dyn Error>>> =
                Box::new(move |user_repository| {
                    (move |user_repository: &mut MockUserRepository,
                           caller: User,
                           target: Result<User, UserError>|
                          -> Result<(), Box<dyn Error>> {
                        let fetched = target?;
                        let caller_id = caller.id();
                        let fetched_id = fetched.id();
                        user_repository
                            .expect_search()
                            .times(2)
                            .withf(move |filter| {
                                filter.id == Some(caller_id) || filter.id == Some(fetched_id)
                            })
                            .returning(move |filter| {
                                if filter.id == Some(fetched.id()) {
                                    let found = fetched.clone();
                                    Box::pin(async move { Ok(vec![found]) })
                                } else {
                                    let found = caller.clone();
                                    Box::pin(async move { Ok(vec![found]) })
                                }
                            });
                        Ok(())
                    })(
                        user_repository,
                        user(0, "root", None, Role::Admin)?,
                        Ok(target),
                    )?;
                    user_repository
                        .expect_search()
                        .times(1)
                        .returning(move |_| {
                            let found = own.clone();
                            Box::pin(async move { Ok(vec![found]) })
                        });
                    Ok(())
                });
            (move || -> Result<Harness, Box<dyn Error>> {
                let mut user_repository = MockUserRepository::new();
                setup(&mut user_repository)?;
                user_repository
                    .expect_save()
                    .times(1)
                    .returning(|user| Box::pin(async move { Ok(user) }));

                let unit_of_work = TestUnitOfWork {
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
                    users: user_repository,
                    ..TestUnitOfWork::default()
                };
                let committed = Arc::clone(&unit_of_work.committed);
                let rolled_back = Arc::clone(&unit_of_work.rolled_back);
                let factory = TestFactory::new(unit_of_work);
                Ok(Harness {
                    use_case: UpdateUser::new(Arc::new(factory)),
                    committed,
                    rolled_back,
                })
            })()
        }?;
        let command = command(0, 2, Some("brad"), None, None);

        // Act
        let response = harness.use_case.execute(command).await?;

        // Assert
        assert_eq!(response.username(), "brad");
        assert!(harness.committed.load(Ordering::SeqCst));
        Ok(())
    }

    #[tokio::test]
    async fn update_user_case_different_email_succeeds() -> Result<(), Box<dyn Error>> {
        // Arrange
        let harness = {
            let setup: Box<dyn FnOnce(&mut MockUserRepository) -> Result<(), Box<dyn Error>>> =
                Box::new(|user_repository| {
                    (move |user_repository: &mut MockUserRepository,
                           caller: User,
                           target: Result<User, UserError>|
                          -> Result<(), Box<dyn Error>> {
                        let fetched = target?;
                        let caller_id = caller.id();
                        let fetched_id = fetched.id();
                        user_repository
                            .expect_search()
                            .times(2)
                            .withf(move |filter| {
                                filter.id == Some(caller_id) || filter.id == Some(fetched_id)
                            })
                            .returning(move |filter| {
                                if filter.id == Some(fetched.id()) {
                                    let found = fetched.clone();
                                    Box::pin(async move { Ok(vec![found]) })
                                } else {
                                    let found = caller.clone();
                                    Box::pin(async move { Ok(vec![found]) })
                                }
                            });
                        Ok(())
                    })(
                        user_repository,
                        user(0, "root", None, Role::Admin)?,
                        user(2, "brad", None, Role::Standard),
                    )?;
                    (move |user_repository: &mut MockUserRepository| {
                        user_repository
                            .expect_search()
                            .times(1)
                            .returning(|_| Box::pin(async { Ok(Vec::new()) }));
                    })(user_repository);
                    Ok(())
                });
            (move || -> Result<Harness, Box<dyn Error>> {
                let mut user_repository = MockUserRepository::new();
                setup(&mut user_repository)?;
                user_repository
                    .expect_save()
                    .times(1)
                    .returning(|user| Box::pin(async move { Ok(user) }));

                let unit_of_work = TestUnitOfWork {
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
                    users: user_repository,
                    ..TestUnitOfWork::default()
                };
                let committed = Arc::clone(&unit_of_work.committed);
                let rolled_back = Arc::clone(&unit_of_work.rolled_back);
                let factory = TestFactory::new(unit_of_work);
                Ok(Harness {
                    use_case: UpdateUser::new(Arc::new(factory)),
                    committed,
                    rolled_back,
                })
            })()
        }?;
        let command = command(0, 2, None, Some("Alice@example.com"), None);

        // Act
        let response = harness.use_case.execute(command).await?;

        // Assert
        assert_eq!(response.email(), Some("Alice@example.com"));
        assert!(harness.committed.load(Ordering::SeqCst));
        Ok(())
    }

    #[tokio::test]
    async fn update_user_raced_duplicate_returns_user_already_exists() -> Result<(), Box<dyn Error>>
    {
        // Arrange
        let mut user_repository = MockUserRepository::new();
        (move |user_repository: &mut MockUserRepository,
               caller: User,
               target: Result<User, UserError>|
              -> Result<(), Box<dyn Error>> {
            let fetched = target?;
            let caller_id = caller.id();
            let fetched_id = fetched.id();
            user_repository
                .expect_search()
                .times(2)
                .withf(move |filter| filter.id == Some(caller_id) || filter.id == Some(fetched_id))
                .returning(move |filter| {
                    if filter.id == Some(fetched.id()) {
                        let found = fetched.clone();
                        Box::pin(async move { Ok(vec![found]) })
                    } else {
                        let found = caller.clone();
                        Box::pin(async move { Ok(vec![found]) })
                    }
                });
            Ok(())
        })(
            &mut user_repository,
            user(0, "root", None, Role::Admin)?,
            user(2, "brad", None, Role::Standard),
        )?;
        (move |user_repository: &mut MockUserRepository| {
            user_repository
                .expect_search()
                .times(1)
                .returning(|_| Box::pin(async { Ok(Vec::new()) }));
        })(&mut user_repository);
        user_repository
            .expect_save()
            .times(1)
            .returning(|_| Box::pin(async { Err(RepositoryError::AlreadyExist) }));

        let unit_of_work = TestUnitOfWork {
            users: user_repository,
            ..TestUnitOfWork::default()
        };
        let _committed = Arc::clone(&unit_of_work.committed);
        let rolled_back = Arc::clone(&unit_of_work.rolled_back);
        let factory = TestFactory::new(unit_of_work);
        let use_case: UseCase = UpdateUser::new(Arc::new(factory));
        let command = command(0, 2, Some("renamed"), None, None);

        // Act
        let result = use_case.execute(command).await;

        // Assert
        assert!(matches!(result, Err(UpdateUserError::UserAlreadyExists)));
        assert!(rolled_back.load(Ordering::SeqCst));
        Ok(())
    }

    // proves: SCN-USER-021-I — Business rule
    #[tokio::test]
    async fn update_user_root_updates_its_own_email() -> Result<(), Box<dyn Error>> {
        // Arrange
        let caller = user(0, "root", None, Role::Admin)?;
        let target = user(0, "root", Some("old@example.com"), Role::Admin)?;
        let mut user_repository = MockUserRepository::new();
        let mut queued = vec![caller, target];
        user_repository
            .expect_search()
            .times(2)
            .returning(move |_| {
                let next = if queued.is_empty() {
                    None
                } else {
                    Some(queued.remove(0))
                };
                Box::pin(async move { Ok(next.into_iter().collect()) })
            });
        user_repository
            .expect_search()
            .times(1)
            .withf(|filter| filter.email.as_deref() == Some("new@example.com"))
            .returning(|_| Box::pin(async { Ok(Vec::new()) }));
        user_repository
            .expect_save()
            .times(1)
            .withf(|root| root.email() == Some("new@example.com"))
            .returning(|root| Box::pin(async { Ok(root) }));
        let unit_of_work = TestUnitOfWork {
            users: user_repository,
            ..TestUnitOfWork::default()
        };
        let committed = Arc::clone(&unit_of_work.committed);
        let factory = TestFactory::new(unit_of_work);
        let use_case: UseCase = UpdateUser::new(Arc::new(factory));

        // Act
        let response = use_case
            .execute(command(0, 0, None, Some("new@example.com"), None))
            .await?;

        // Assert
        assert_eq!(response.email(), Some("new@example.com"));
        assert!(committed.load(Ordering::SeqCst));
        Ok(())
    }

    #[tokio::test]
    async fn update_user_root_username_change_is_refused() -> Result<(), Box<dyn Error>> {
        // Arrange
        let caller = user(0, "root", None, Role::Admin)?;
        let target = user(0, "root", None, Role::Admin)?;
        let mut user_repository = MockUserRepository::new();
        let mut queued = vec![caller, target];
        user_repository
            .expect_search()
            .times(2)
            .returning(move |_| {
                let next = if queued.is_empty() {
                    None
                } else {
                    Some(queued.remove(0))
                };
                Box::pin(async move { Ok(next.into_iter().collect()) })
            });
        let unit_of_work = TestUnitOfWork {
            users: user_repository,
            ..TestUnitOfWork::default()
        };
        let rolled_back = Arc::clone(&unit_of_work.rolled_back);
        let factory = TestFactory::new(unit_of_work);
        let use_case: UseCase = UpdateUser::new(Arc::new(factory));

        // Act
        let result = use_case
            .execute(command(0, 0, Some("renamed-root"), None, None))
            .await;

        // Assert
        assert!(matches!(result, Err(UpdateUserError::TargetNotModifiable)));
        assert!(rolled_back.load(Ordering::SeqCst));
        Ok(())
    }

    #[tokio::test]
    async fn update_user_root_role_change_is_refused() -> Result<(), Box<dyn Error>> {
        // Arrange
        let caller = user(0, "root", None, Role::Admin)?;
        let target = user(0, "root", None, Role::Admin)?;
        let mut user_repository = MockUserRepository::new();
        let mut queued = vec![caller, target];
        user_repository
            .expect_search()
            .times(2)
            .returning(move |_| {
                let next = if queued.is_empty() {
                    None
                } else {
                    Some(queued.remove(0))
                };
                Box::pin(async move { Ok(next.into_iter().collect()) })
            });
        let unit_of_work = TestUnitOfWork {
            users: user_repository,
            ..TestUnitOfWork::default()
        };
        let rolled_back = Arc::clone(&unit_of_work.rolled_back);
        let factory = TestFactory::new(unit_of_work);
        let use_case: UseCase = UpdateUser::new(Arc::new(factory));

        // Act
        let result = use_case
            .execute(command(0, 0, None, None, Some(Role::Standard)))
            .await;

        // Assert
        assert!(matches!(result, Err(UpdateUserError::TargetNotModifiable)));
        assert!(rolled_back.load(Ordering::SeqCst));
        Ok(())
    }

    #[tokio::test]
    async fn update_user_another_caller_cannot_change_the_root_email() -> Result<(), Box<dyn Error>>
    {
        // Arrange
        let caller = user(7, "admin", None, Role::Admin)?;
        let target = user(0, "root", None, Role::Admin)?;
        let mut user_repository = MockUserRepository::new();
        let mut queued = vec![caller, target];
        user_repository
            .expect_search()
            .times(2)
            .returning(move |_| {
                let next = if queued.is_empty() {
                    None
                } else {
                    Some(queued.remove(0))
                };
                Box::pin(async move { Ok(next.into_iter().collect()) })
            });
        let unit_of_work = TestUnitOfWork {
            users: user_repository,
            ..TestUnitOfWork::default()
        };
        let rolled_back = Arc::clone(&unit_of_work.rolled_back);
        let factory = TestFactory::new(unit_of_work);
        let use_case: UseCase = UpdateUser::new(Arc::new(factory));

        // Act
        let result = use_case
            .execute(command(7, 0, None, Some("new@example.com"), None))
            .await;

        // Assert
        assert!(matches!(result, Err(UpdateUserError::TargetNotModifiable)));
        assert!(rolled_back.load(Ordering::SeqCst));
        Ok(())
    }

    #[tokio::test]
    async fn update_user_root_email_taken_is_refused() -> Result<(), Box<dyn Error>> {
        // Arrange
        let caller = user(0, "root", None, Role::Admin)?;
        let target = user(0, "root", Some("old@example.com"), Role::Admin)?;
        let mut user_repository = MockUserRepository::new();
        let mut queued = vec![caller, target];
        user_repository
            .expect_search()
            .times(2)
            .returning(move |_| {
                let next = if queued.is_empty() {
                    None
                } else {
                    Some(queued.remove(0))
                };
                Box::pin(async move { Ok(next.into_iter().collect()) })
            });
        let holder = user(1, "holder", Some("taken@example.com"), Role::Standard)?;
        user_repository
            .expect_search()
            .times(1)
            .withf(|filter| filter.email.as_deref() == Some("taken@example.com"))
            .returning(move |_| {
                let found = holder.clone();
                Box::pin(async move { Ok(vec![found]) })
            });
        let unit_of_work = TestUnitOfWork {
            users: user_repository,
            ..TestUnitOfWork::default()
        };
        let rolled_back = Arc::clone(&unit_of_work.rolled_back);
        let factory = TestFactory::new(unit_of_work);
        let use_case: UseCase = UpdateUser::new(Arc::new(factory));

        // Act
        let result = use_case
            .execute(command(0, 0, None, Some("taken@example.com"), None))
            .await;

        // Assert
        assert!(matches!(result, Err(UpdateUserError::EmailAlreadyExists)));
        assert!(rolled_back.load(Ordering::SeqCst));
        Ok(())
    }
}
