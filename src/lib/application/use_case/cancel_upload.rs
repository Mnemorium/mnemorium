//! The `CancelUpload` use case.

use crate::application::authorization::authorize;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use chrono::Utc;

use tracing::info;

use crate::application::port::{CancelUploadCommand, CancelUploadError, CancelUploadUseCase};
use crate::application::use_case::{expiry, staged_path};
use crate::domain::NumericID;
use crate::domain::model::{Action, ResourceKind, ResourceRef};
use crate::domain::port::{
    AssetUnitOfWork, FileStorage, IdentityUnitOfWork, ResourceRepository as _, UnitOfWork as _,
    UnitOfWorkFactory, UploadFilter, UploadRepository as _, UserFilter, UserRepository as _,
    UserUnitOfWork,
};

enum Flow<T, E> {
    Failed(E),
    Reaped,
    Succeeded(T),
}

pub(crate) struct CancelUpload<F, S> {
    expiry_seconds: u64,
    file_storage: Arc<S>,
    unit_of_work_factory: Arc<F>,
}

impl<F: UnitOfWorkFactory, S: FileStorage> CancelUpload<F, S> {
    #[must_use]
    pub(crate) fn new(
        unit_of_work_factory: Arc<F>,
        file_storage: Arc<S>,
        expiry_seconds: u64,
    ) -> Self {
        Self {
            expiry_seconds,
            file_storage,
            unit_of_work_factory,
        }
    }
}

impl<F, S> CancelUploadUseCase for CancelUpload<F, S>
where
    F: UnitOfWorkFactory,
    F::Uow: AssetUnitOfWork + IdentityUnitOfWork + UserUnitOfWork,
    S: FileStorage,
{
    fn execute<'future>(
        &'future self,
        command: CancelUploadCommand,
    ) -> Pin<Box<dyn Future<Output = Result<(), CancelUploadError>> + Send + 'future>> {
        let expiry_seconds = self.expiry_seconds;
        let file_storage = Arc::clone(&self.file_storage);
        let unit_of_work_factory = Arc::clone(&self.unit_of_work_factory);

        Box::pin(async move {
            let mut unit_of_work = unit_of_work_factory
                .begin_write()
                .await
                .map_err(|error| CancelUploadError::Unknown(error.into()))?;

            let flow = async {
                let caller = match unit_of_work
                    .users()
                    .search(&UserFilter {
                        id: Some(command.user_id()),
                        ..UserFilter::default()
                    })
                    .await
                {
                    Ok(found) => match found.into_iter().next() {
                        Some(caller) => caller,
                        None => return Flow::Failed(CancelUploadError::NoSuchCaller),
                    },
                    Err(error) => return Flow::Failed(CancelUploadError::Unknown(error.into())),
                };

                let found = match unit_of_work
                    .uploads()
                    .search(&UploadFilter {
                        id: Some(command.upload_id()),
                        ..UploadFilter::default()
                    })
                    .await
                {
                    Ok(found) => found,
                    Err(error) => return Flow::Failed(CancelUploadError::Unknown(error.into())),
                };
                let Some(upload) = found.into_iter().next() else {
                    return Flow::Failed(CancelUploadError::NoSuchUpload);
                };

                // important: Owner-only: a caller who is not the upload's owner must not
                // see it. The denial is a security decision the use case owns,
                // so it logs the catalogued `authz_failed` event once
                // (`OBS-002`, `OBS-006`); the caller still receives the
                // not-found result, never a disclosure of the owner.
                if authorize(
                    &mut unit_of_work.resources(),
                    &caller,
                    ResourceRef::new(ResourceKind::Upload, upload.id()),
                    Action::ReplaceMedia,
                    None,
                )
                .await
                .is_err()
                {
                    return Flow::Failed(CancelUploadError::NoSuchUpload);
                }

                let expires_at = match expiry(expiry_seconds, upload.created_at()) {
                    Ok(expires_at) => expires_at,
                    Err(error) => return Flow::Failed(CancelUploadError::Unknown(error)),
                };
                if !upload.is_finished() && Utc::now().naive_utc() > expires_at {
                    discard_staged(&file_storage, command.upload_id()).await;
                    if unit_of_work
                        .uploads()
                        .delete(&UploadFilter {
                            id: Some(command.upload_id()),
                            ..UploadFilter::default()
                        })
                        .await
                        .is_err()
                    {
                        // important: The repository adapter owns the failure log, so a failed cleanup is swallowed.
                    }
                    if unit_of_work
                        .resources()
                        .delete(ResourceRef::new(ResourceKind::Upload, command.upload_id()))
                        .await
                        .is_err()
                    {
                        return Flow::Failed(CancelUploadError::Unknown(anyhow::anyhow!(
                            "the expired upload resource could not be removed"
                        )));
                    }
                    return Flow::Reaped;
                }

                // important: A finished session's content is already the caller's library
                // content, and a session being verified is mid-completion:
                // neither can be cancelled.
                if upload.is_finished() || upload.is_verifying() {
                    return Flow::Failed(CancelUploadError::NotCancellable);
                }

                // important: The staged content is removed before the row so no session
                // ever points at a file that is already gone; a failed deletion
                // is best-effort and the reaper removes the orphan later.
                discard_staged(&file_storage, upload.id()).await;
                let deleted = unit_of_work
                    .uploads()
                    .delete(&UploadFilter {
                        id: Some(upload.id()),
                        ..UploadFilter::default()
                    })
                    .await;
                match deleted {
                    Ok(true) => {
                        if let Err(error) = unit_of_work
                            .resources()
                            .delete(ResourceRef::new(ResourceKind::Upload, upload.id()))
                            .await
                        {
                            return Flow::Failed(CancelUploadError::Unknown(error.into()));
                        }
                        Flow::Succeeded(())
                    }
                    Ok(false) => Flow::Failed(CancelUploadError::NoSuchUpload),
                    Err(error) => Flow::Failed(CancelUploadError::Unknown(error.into())),
                }
            }
            .await;

            match flow {
                Flow::Succeeded(()) => {
                    unit_of_work
                        .commit()
                        .await
                        .map_err(|error| CancelUploadError::Unknown(error.into()))?;
                    info!(
                        target: "security",
                        event = "upload",
                        actor = command.user_id(),
                        upload = %command.upload_id().to_string(),
                        outcome = %"cancelled",
                        "upload activity"
                    );
                    Ok(())
                }
                Flow::Reaped => {
                    unit_of_work
                        .commit()
                        .await
                        .map_err(|error| CancelUploadError::Unknown(error.into()))?;
                    Err(CancelUploadError::NoSuchUpload)
                }
                Flow::Failed(error) => {
                    let _rollback = unit_of_work.rollback().await;
                    Err(error)
                }
            }
        })
    }
}

async fn discard_staged<S>(file_storage: &Arc<S>, upload_id: NumericID)
where
    S: FileStorage,
{
    if file_storage
        .delete_upload_file(&staged_path(upload_id))
        .await
        .is_err()
    {}
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::use_case::test_fixtures::TTL_SECONDS;
    use crate::domain::model::{ChunkBitmap, IntegrityHash, Upload};
    use rstest::fixture;

    use crate::domain::port::{
        MockFileStorage, MockUploadRepository, RepositoryError, StorageError,
    };

    use crate::test_helpers::*;
    use chrono::NaiveDateTime;
    use std::error::Error;
    use std::sync::atomic::{AtomicBool, Ordering};

    type UseCase = CancelUpload<TestFactory, MockFileStorage>;

    struct Harness {
        committed: Arc<AtomicBool>,
        rolled_back: Arc<AtomicBool>,
        use_case: UseCase,
    }

    #[fixture]
    fn timestamp() -> NaiveDateTime {
        chrono::Utc::now().naive_utc()
    }

    fn expire(moment: NaiveDateTime) -> NaiveDateTime {
        let ttl_seconds = i64::try_from(TTL_SECONDS).unwrap_or(i64::MAX);
        moment
            .checked_sub_signed(chrono::Duration::seconds(ttl_seconds))
            .and_then(|instant| instant.checked_sub_signed(chrono::Duration::seconds(1)))
            .unwrap_or(moment)
    }

    fn upload(
        user_id: i64,
        is_finished: bool,
        is_verifying: bool,
        created_at: NaiveDateTime,
    ) -> Result<Upload, RepositoryError> {
        let mut bitmap = ChunkBitmap::try_new(1).map_err(|_| RepositoryError::OperationFailed)?;
        bitmap
            .mark_received(0)
            .map_err(|_| RepositoryError::OperationFailed)?;
        Upload::try_new(
            5,
            user_id,
            "clip.mp4".to_owned(),
            4,
            "video/mp4".to_owned(),
            CHUNK_SIZE,
            IntegrityHash::try_new(DIGEST.to_owned())
                .map_err(|_| RepositoryError::OperationFailed)?,
            bitmap,
            is_finished,
            is_verifying,
            None,
            created_at,
        )
        .map_err(|_| RepositoryError::OperationFailed)
    }

    #[tokio::test]
    async fn cancel_upload_pending_session_deletes_the_session_and_its_content()
    -> Result<(), Box<dyn Error>> {
        // Arrange
        let mut uploads = MockUploadRepository::new();
        (move |uploads: &mut MockUploadRepository, upload: Upload| {
            uploads.expect_search().times(1).returning(move |_| {
                let stored = upload.clone();
                Box::pin(async move { Ok(vec![stored]) })
            });
        })(&mut uploads, upload(3, false, false, timestamp())?);
        uploads
            .expect_delete()
            .times(1)
            .returning(|_| Box::pin(async { Ok(true) }));
        let mut file_storage = MockFileStorage::new();
        (move |file_storage: &mut MockFileStorage| {
            file_storage
                .expect_delete_upload_file()
                .times(1)
                .returning(|_| Box::pin(async { Ok(()) }));
        })(&mut file_storage);
        let harness =
            (move |uploads: MockUploadRepository, file_storage: MockFileStorage| -> Harness {
                let unit_of_work = TestUnitOfWork {
                    uploads,
                    ..TestUnitOfWork::with_any_caller()
                };
                let harness = AssetFactoryHarness::new(unit_of_work);
                Harness {
                    use_case: CancelUpload::new(
                        Arc::clone(&harness.factory),
                        Arc::new(file_storage),
                        TTL_SECONDS,
                    ),
                    committed: harness.committed,
                    rolled_back: harness.rolled_back,
                }
            })(uploads, file_storage);

        // Act
        let result = harness
            .use_case
            .execute(CancelUploadCommand::new(5, 3))
            .await;

        // Assert
        assert!(result.is_ok());
        assert!(harness.committed.load(Ordering::SeqCst));
        assert!(!harness.rolled_back.load(Ordering::SeqCst));
        Ok(())
    }

    #[tokio::test]
    async fn cancel_upload_pending_session_deletes_the_upload_resource()
    -> Result<(), Box<dyn Error>> {
        // Arrange
        let mut uploads = MockUploadRepository::new();
        (move |uploads: &mut MockUploadRepository, upload: Upload| {
            uploads.expect_search().times(1).returning(move |_| {
                let stored = upload.clone();
                Box::pin(async move { Ok(vec![stored]) })
            });
        })(&mut uploads, upload(3, false, false, timestamp())?);
        uploads
            .expect_delete()
            .times(1)
            .returning(|_| Box::pin(async { Ok(true) }));
        let mut resources = (move || -> crate::domain::port::MockResourceRepository {
            let mut resources = crate::domain::port::MockResourceRepository::new();
            resources.expect_search().returning(|filter, caller| {
                let user_id = caller.id();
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
            resources
                .expect_search_many()
                .returning(|addresses, caller| {
                    let user_id = caller.id();
                    let found = addresses
                        .iter()
                        .map(|address| {
                            let resource = crate::domain::model::Resource::from_stored(
                                1,
                                address.kind(),
                                address.id(),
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
                            crate::domain::model::ResourceAccess::new(
                                resource,
                                Vec::new(),
                                vec![grant],
                                Vec::new(),
                            )
                        })
                        .collect::<Vec<_>>();
                    Box::pin(async move { Ok(found) })
                });
            resources.expect_create().returning(|new_resource| {
                let resource = crate::domain::model::Resource::from_stored(
                    1,
                    new_resource.kind,
                    new_resource.entity_id,
                    new_resource.owner_id,
                    None,
                    new_resource.visibility,
                );
                Box::pin(async move { Ok(resource) })
            });
            resources
        })();
        resources
            .expect_delete()
            .times(1)
            .withf(|address| address.kind() == ResourceKind::Upload && address.id() == 5)
            .returning(|_| Box::pin(async { Ok(true) }));
        let mut file_storage = MockFileStorage::new();
        (move |file_storage: &mut MockFileStorage| {
            file_storage
                .expect_delete_upload_file()
                .times(1)
                .returning(|_| Box::pin(async { Ok(()) }));
        })(&mut file_storage);
        let unit_of_work = TestUnitOfWork {
            resources,
            uploads,
            ..TestUnitOfWork::with_any_caller()
        };
        let harness = AssetFactoryHarness::new(unit_of_work);
        let use_case = CancelUpload::new(
            Arc::clone(&harness.factory),
            Arc::new(file_storage),
            TTL_SECONDS,
        );

        // Act
        let result = use_case.execute(CancelUploadCommand::new(5, 3)).await;

        // Assert: the upload's resource row is removed with its session, so the
        assert!(result.is_ok());
        assert!(harness.committed.load(Ordering::SeqCst));
        Ok(())
    }

    #[tokio::test]
    async fn cancel_upload_unknown_session_returns_no_such_upload() -> Result<(), Box<dyn Error>> {
        // Arrange
        let mut uploads = MockUploadRepository::new();
        uploads
            .expect_search()
            .times(1)
            .returning(|_| Box::pin(async { Ok(Vec::new()) }));
        let harness =
            (move |uploads: MockUploadRepository, file_storage: MockFileStorage| -> Harness {
                let unit_of_work = TestUnitOfWork {
                    uploads,
                    ..TestUnitOfWork::with_any_caller()
                };
                let harness = AssetFactoryHarness::new(unit_of_work);
                Harness {
                    use_case: CancelUpload::new(
                        Arc::clone(&harness.factory),
                        Arc::new(file_storage),
                        TTL_SECONDS,
                    ),
                    committed: harness.committed,
                    rolled_back: harness.rolled_back,
                }
            })(uploads, MockFileStorage::new());

        // Act
        let result = harness
            .use_case
            .execute(CancelUploadCommand::new(5, 3))
            .await;

        // Assert
        assert!(matches!(result, Err(CancelUploadError::NoSuchUpload)));
        assert!(harness.rolled_back.load(Ordering::SeqCst));
        Ok(())
    }
    #[tokio::test]
    async fn cancel_upload_finished_session_returns_not_cancellable() -> Result<(), Box<dyn Error>>
    {
        // Arrange
        let mut uploads = MockUploadRepository::new();
        (move |uploads: &mut MockUploadRepository, upload: Upload| {
            uploads.expect_search().times(1).returning(move |_| {
                let stored = upload.clone();
                Box::pin(async move { Ok(vec![stored]) })
            });
        })(&mut uploads, upload(3, true, false, timestamp())?);
        let harness =
            (move |uploads: MockUploadRepository, file_storage: MockFileStorage| -> Harness {
                let unit_of_work = TestUnitOfWork {
                    uploads,
                    ..TestUnitOfWork::with_any_caller()
                };
                let harness = AssetFactoryHarness::new(unit_of_work);
                Harness {
                    use_case: CancelUpload::new(
                        Arc::clone(&harness.factory),
                        Arc::new(file_storage),
                        TTL_SECONDS,
                    ),
                    committed: harness.committed,
                    rolled_back: harness.rolled_back,
                }
            })(uploads, MockFileStorage::new());

        // Act
        let result = harness
            .use_case
            .execute(CancelUploadCommand::new(5, 3))
            .await;

        // Assert: the completed file is untouched and the session survives.
        assert!(matches!(result, Err(CancelUploadError::NotCancellable)));
        assert!(harness.rolled_back.load(Ordering::SeqCst));
        Ok(())
    }

    #[tokio::test]
    async fn cancel_upload_verifying_session_returns_not_cancellable() -> Result<(), Box<dyn Error>>
    {
        // Arrange
        let mut uploads = MockUploadRepository::new();
        (move |uploads: &mut MockUploadRepository, upload: Upload| {
            uploads.expect_search().times(1).returning(move |_| {
                let stored = upload.clone();
                Box::pin(async move { Ok(vec![stored]) })
            });
        })(&mut uploads, upload(3, false, true, timestamp())?);
        let harness =
            (move |uploads: MockUploadRepository, file_storage: MockFileStorage| -> Harness {
                let unit_of_work = TestUnitOfWork {
                    uploads,
                    ..TestUnitOfWork::with_any_caller()
                };
                let harness = AssetFactoryHarness::new(unit_of_work);
                Harness {
                    use_case: CancelUpload::new(
                        Arc::clone(&harness.factory),
                        Arc::new(file_storage),
                        TTL_SECONDS,
                    ),
                    committed: harness.committed,
                    rolled_back: harness.rolled_back,
                }
            })(uploads, MockFileStorage::new());

        // Act
        let result = harness
            .use_case
            .execute(CancelUploadCommand::new(5, 3))
            .await;

        // Assert
        assert!(matches!(result, Err(CancelUploadError::NotCancellable)));
        assert!(harness.rolled_back.load(Ordering::SeqCst));
        Ok(())
    }

    #[tokio::test]
    async fn cancel_upload_expired_session_returns_no_such_upload() -> Result<(), Box<dyn Error>> {
        // Arrange
        let mut uploads = MockUploadRepository::new();
        (move |uploads: &mut MockUploadRepository, upload: Upload| {
            uploads.expect_search().times(1).returning(move |_| {
                let stored = upload.clone();
                Box::pin(async move { Ok(vec![stored]) })
            });
        })(&mut uploads, upload(3, false, false, expire(timestamp()))?);
        uploads
            .expect_delete()
            .times(1)
            .returning(|_| Box::pin(async { Ok(true) }));
        let mut file_storage = MockFileStorage::new();
        (move |file_storage: &mut MockFileStorage| {
            file_storage
                .expect_delete_upload_file()
                .times(1)
                .returning(|_| Box::pin(async { Ok(()) }));
        })(&mut file_storage);
        let harness =
            (move |uploads: MockUploadRepository, file_storage: MockFileStorage| -> Harness {
                let unit_of_work = TestUnitOfWork {
                    uploads,
                    ..TestUnitOfWork::with_any_caller()
                };
                let harness = AssetFactoryHarness::new(unit_of_work);
                Harness {
                    use_case: CancelUpload::new(
                        Arc::clone(&harness.factory),
                        Arc::new(file_storage),
                        TTL_SECONDS,
                    ),
                    committed: harness.committed,
                    rolled_back: harness.rolled_back,
                }
            })(uploads, file_storage);

        // Act
        let result = harness
            .use_case
            .execute(CancelUploadCommand::new(5, 3))
            .await;

        // Assert: the expired session is removed and reported as unknown.
        assert!(matches!(result, Err(CancelUploadError::NoSuchUpload)));
        assert!(harness.committed.load(Ordering::SeqCst));
        Ok(())
    }

    #[tokio::test]
    async fn cancel_upload_staged_delete_failure_still_cancels() -> Result<(), Box<dyn Error>> {
        // Arrange: a failed staged-file deletion is best-effort; the reaper
        let mut uploads = MockUploadRepository::new();
        (move |uploads: &mut MockUploadRepository, upload: Upload| {
            uploads.expect_search().times(1).returning(move |_| {
                let stored = upload.clone();
                Box::pin(async move { Ok(vec![stored]) })
            });
        })(&mut uploads, upload(3, false, false, timestamp())?);
        uploads
            .expect_delete()
            .times(1)
            .returning(|_| Box::pin(async { Ok(true) }));
        let mut file_storage = MockFileStorage::new();
        file_storage
            .expect_delete_upload_file()
            .times(1)
            .returning(|_| Box::pin(async { Err(StorageError::OperationFailed) }));
        let harness =
            (move |uploads: MockUploadRepository, file_storage: MockFileStorage| -> Harness {
                let unit_of_work = TestUnitOfWork {
                    uploads,
                    ..TestUnitOfWork::with_any_caller()
                };
                let harness = AssetFactoryHarness::new(unit_of_work);
                Harness {
                    use_case: CancelUpload::new(
                        Arc::clone(&harness.factory),
                        Arc::new(file_storage),
                        TTL_SECONDS,
                    ),
                    committed: harness.committed,
                    rolled_back: harness.rolled_back,
                }
            })(uploads, file_storage);

        // Act
        let result = harness
            .use_case
            .execute(CancelUploadCommand::new(5, 3))
            .await;

        // Assert
        assert!(result.is_ok());
        assert!(harness.committed.load(Ordering::SeqCst));
        Ok(())
    }

    #[tokio::test]
    async fn cancel_upload_search_failure_returns_unknown() -> Result<(), Box<dyn Error>> {
        // Arrange
        let mut uploads = MockUploadRepository::new();
        uploads
            .expect_search()
            .times(1)
            .returning(|_| Box::pin(async { Err(RepositoryError::OperationFailed) }));
        let harness =
            (move |uploads: MockUploadRepository, file_storage: MockFileStorage| -> Harness {
                let unit_of_work = TestUnitOfWork {
                    uploads,
                    ..TestUnitOfWork::with_any_caller()
                };
                let harness = AssetFactoryHarness::new(unit_of_work);
                Harness {
                    use_case: CancelUpload::new(
                        Arc::clone(&harness.factory),
                        Arc::new(file_storage),
                        TTL_SECONDS,
                    ),
                    committed: harness.committed,
                    rolled_back: harness.rolled_back,
                }
            })(uploads, MockFileStorage::new());

        // Act
        let result = harness
            .use_case
            .execute(CancelUploadCommand::new(5, 3))
            .await;

        // Assert
        assert!(matches!(result, Err(CancelUploadError::Unknown(_))));
        assert!(harness.rolled_back.load(Ordering::SeqCst));
        Ok(())
    }
}
