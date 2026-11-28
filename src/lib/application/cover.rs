//! The one cover-art rule every use case that writes a cover calls.
//!
//! A cover names an image through its backing file's resource, and the caller
//! must be able to view that file: referencing another caller's artwork is the
//! same violation whether the reference is stored on a gallery item, a playlist
//! or a catalogue row. The check mirrors the read decision in `get_image`, so a
//! caller may attach exactly the artwork it could render.

use crate::application::authorization::authorize;
use crate::domain::NumericID;
use crate::domain::model::{Action, ResourceKind, ResourceRef, User, Visibility};
use crate::domain::port::{
    IdentityUnitOfWork, ImageFilter, ImageRepository as _, LibraryUnitOfWork, NewResource,
    RepositoryError, ResourceFilter, ResourceRepository as _,
};

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum CoverAttachError {
    #[error("the image already backs another cover")]
    Conflict,
    #[error("the cover could not be attached: {0}")]
    Unknown(#[source] anyhow::Error),
}

pub(crate) async fn ensure_holder<U>(
    unit_of_work: &mut U,
    caller: &User,
    holder: ResourceRef,
    parent: ResourceRef,
) -> Result<(), CoverAttachError>
where
    U: IdentityUnitOfWork,
{
    let found = unit_of_work
        .resources()
        .search(
            &ResourceFilter {
                entity_id: Some(holder.id()),
                kind: Some(holder.kind()),
                ..ResourceFilter::default()
            },
            caller,
        )
        .await
        .map_err(|error| CoverAttachError::Unknown(error.into()))?;
    if !found.is_empty() {
        return Ok(());
    }
    match unit_of_work
        .resources()
        .create(NewResource {
            auth_parent: Some(parent),
            entity_id: holder.id(),
            kind: holder.kind(),
            owner_id: None,
            visibility: Visibility::Public,
        })
        .await
    {
        Ok(_) | Err(RepositoryError::AlreadyExist) => Ok(()),
        Err(error) => Err(CoverAttachError::Unknown(error.into())),
    }
}

pub(crate) async fn attach<U>(
    unit_of_work: &mut U,
    caller: &User,
    holder: ResourceRef,
    owner_id: Option<NumericID>,
    cover_image_id: Option<NumericID>,
) -> Result<(), CoverAttachError>
where
    U: IdentityUnitOfWork + LibraryUnitOfWork,
{
    let Some(identifier) = cover_image_id else {
        return Ok(());
    };
    let image = unit_of_work
        .images()
        .search(&ImageFilter {
            id: Some(identifier),
            ..ImageFilter::default()
        })
        .await
        .map_err(|error| CoverAttachError::Unknown(error.into()))?
        .into_iter()
        .next()
        .ok_or(CoverAttachError::Conflict)?;

    let holder_resource = unit_of_work
        .resources()
        .search(
            &ResourceFilter {
                entity_id: Some(holder.id()),
                kind: Some(holder.kind()),
                ..ResourceFilter::default()
            },
            caller,
        )
        .await
        .map_err(|error| CoverAttachError::Unknown(error.into()))?
        .into_iter()
        .next()
        .ok_or_else(|| {
            CoverAttachError::Unknown(anyhow::anyhow!("the holder has no stored resource"))
        })?;
    let holder_id = holder_resource.resource().resource_id();

    let image_address = ResourceRef::new(ResourceKind::Image, image.id());
    let image_resource = unit_of_work
        .resources()
        .search(
            &ResourceFilter {
                entity_id: Some(image_address.id()),
                kind: Some(image_address.kind()),
                ..ResourceFilter::default()
            },
            caller,
        )
        .await
        .map_err(|error| CoverAttachError::Unknown(error.into()))?
        .into_iter()
        .next()
        .ok_or_else(|| {
            CoverAttachError::Unknown(anyhow::anyhow!("the cover has no stored resource"))
        })?;
    let image_id = image_resource.resource().resource_id();
    match image_resource.resource().auth_parent_id() {
        Some(parent) if parent == holder_id => return Ok(()),
        Some(_) => return Err(CoverAttachError::Conflict),
        None => {}
    }

    let attached = unit_of_work
        .resources()
        .reassign_owner(image_address, owner_id, Some(holder_id))
        .await
        .map_err(|error| CoverAttachError::Unknown(error.into()))?;
    if !attached {
        return Err(CoverAttachError::Unknown(anyhow::anyhow!(
            "the cover resource vanished while attaching"
        )));
    }
    let file_address = ResourceRef::new(ResourceKind::File, image.file_id());
    let file_attached = unit_of_work
        .resources()
        .reassign_owner(file_address, owner_id, Some(image_id))
        .await
        .map_err(|error| CoverAttachError::Unknown(error.into()))?;
    if !file_attached {
        return Err(CoverAttachError::Unknown(anyhow::anyhow!(
            "the backing file has no stored resource"
        )));
    }
    Ok(())
}

pub(crate) async fn is_viewable<U>(
    unit_of_work: &mut U,
    caller: &User,
    cover_image_id: Option<NumericID>,
) -> bool
where
    U: IdentityUnitOfWork + LibraryUnitOfWork,
{
    let Some(identifier) = cover_image_id else {
        return true;
    };
    let found = match unit_of_work
        .images()
        .search(&ImageFilter {
            id: Some(identifier),
            ..ImageFilter::default()
        })
        .await
    {
        Ok(found) => found.into_iter().next(),
        Err(_) => return false,
    };
    let Some(image) = found else {
        return false;
    };
    authorize(
        &mut unit_of_work.resources(),
        caller,
        ResourceRef::new(ResourceKind::File, image.file_id()),
        Action::View,
        None,
    )
    .await
    .is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    use rstest::fixture;

    use crate::domain::model::{Orientation, Role};
    use crate::domain::port::{MockImageRepository, MockResourceRepository};
    use crate::test_helpers::TestUnitOfWork;
    use std::error::Error;

    #[fixture]
    fn caller() -> Result<User, Box<dyn Error>> {
        Ok(User::try_new(
            1,
            "alice".to_owned(),
            None,
            1,
            Role::Standard,
        )?)
    }

    fn image(
        id: NumericID,
        file_id: NumericID,
    ) -> Result<crate::domain::model::Image, Box<dyn Error>> {
        Ok(crate::domain::model::Image::try_new(
            id,
            "cover.png".to_owned(),
            10,
            10,
            Orientation::Square,
            chrono::NaiveDate::default(),
            file_id,
            None,
        )?)
    }

    #[tokio::test]
    async fn an_absent_cover_needs_no_lookup() -> Result<(), Box<dyn Error>> {
        // Arrange: a unit of work whose image repository must never be queried.
        let mut unit_of_work = TestUnitOfWork::default();
        let mut images = MockImageRepository::new();
        images.expect_search().times(0);
        unit_of_work.images = images;

        // Act
        let viewable = is_viewable(&mut unit_of_work, &caller()?, None).await;

        // Assert
        assert!(viewable);
        Ok(())
    }

    #[tokio::test]
    async fn a_readable_cover_passes() -> Result<(), Box<dyn Error>> {
        // Arrange: the image exists and the caller owns its backing file.
        let mut unit_of_work = TestUnitOfWork::default();
        let stored = image(19, 7)?;
        let mut images = MockImageRepository::new();
        images
            .expect_search()
            .times(1)
            .return_once(move |_| Box::pin(async move { Ok(vec![stored]) }));
        unit_of_work.images = images;

        // Act
        let viewable = is_viewable(&mut unit_of_work, &caller()?, Some(19)).await;

        // Assert
        assert!(viewable);
        Ok(())
    }

    #[tokio::test]
    async fn an_unknown_cover_fails() -> Result<(), Box<dyn Error>> {
        // Arrange: the identifier resolves to no image.
        let mut unit_of_work = TestUnitOfWork::default();
        let mut images = MockImageRepository::new();
        images
            .expect_search()
            .times(1)
            .return_once(|_| Box::pin(async { Ok(Vec::new()) }));
        unit_of_work.images = images;

        // Act
        let viewable = is_viewable(&mut unit_of_work, &caller()?, Some(19)).await;

        // Assert
        assert!(!viewable);
        Ok(())
    }

    #[tokio::test]
    async fn an_unreadable_cover_fails() -> Result<(), Box<dyn Error>> {
        // Arrange: the image exists but its backing file is concealed.
        let mut unit_of_work = TestUnitOfWork::default();
        let stored = image(19, 7)?;
        let mut images = MockImageRepository::new();
        images
            .expect_search()
            .times(1)
            .return_once(move |_| Box::pin(async move { Ok(vec![stored]) }));
        unit_of_work.images = images;
        let mut resources = MockResourceRepository::new();
        resources
            .expect_search()
            .times(1)
            .return_once(|_, _| Box::pin(async { Ok(Vec::new()) }));
        unit_of_work.resources = resources;

        // Act
        let viewable = is_viewable(&mut unit_of_work, &caller()?, Some(19)).await;

        // Assert
        assert!(!viewable);
        Ok(())
    }

    #[tokio::test]
    async fn an_image_lookup_failure_fails() -> Result<(), Box<dyn Error>> {
        // Arrange: the image repository reports a storage failure.
        let mut unit_of_work = TestUnitOfWork::default();
        let mut images = MockImageRepository::new();
        images.expect_search().times(1).return_once(|_| {
            Box::pin(async { Err(crate::domain::port::RepositoryError::OperationFailed) })
        });
        unit_of_work.images = images;

        // Act
        let viewable = is_viewable(&mut unit_of_work, &caller()?, Some(19)).await;

        // Assert
        assert!(!viewable);
        Ok(())
    }
}

#[cfg(test)]
mod attach_tests {
    use super::*;

    use crate::domain::model::{
        Orientation, Resource, ResourceAccess, ResourceKind, Role, Visibility,
    };
    use crate::domain::port::{MockImageRepository, MockResourceRepository};
    use crate::test_helpers::TestUnitOfWork;
    use std::error::Error;

    fn caller() -> Result<User, Box<dyn Error>> {
        Ok(User::try_new(
            1,
            "alice".to_owned(),
            None,
            1,
            Role::Standard,
        )?)
    }

    fn image(
        id: NumericID,
        file_id: NumericID,
    ) -> Result<crate::domain::model::Image, Box<dyn Error>> {
        Ok(crate::domain::model::Image::try_new(
            id,
            "cover.png".to_owned(),
            10,
            10,
            Orientation::Square,
            chrono::NaiveDate::default(),
            file_id,
            None,
        )?)
    }

    fn access(resource: Resource) -> ResourceAccess {
        ResourceAccess::new(resource, Vec::new(), Vec::new(), Vec::new())
    }

    #[tokio::test]
    async fn a_catalogue_cover_is_owned_by_the_root_admin() -> Result<(), Box<dyn Error>> {
        // Arrange
        let mut unit_of_work = TestUnitOfWork::default();
        let stored = image(19, 7)?;
        let mut images = MockImageRepository::new();
        images
            .expect_search()
            .times(1)
            .return_once(move |_| Box::pin(async move { Ok(vec![stored]) }));
        unit_of_work.images = images;
        let mut resources = MockResourceRepository::new();
        resources.expect_search().returning(|filter, _| {
            let found = match filter.kind {
                Some(ResourceKind::Movie) => access(Resource::from_stored(
                    5,
                    ResourceKind::Movie,
                    7,
                    None,
                    None,
                    Visibility::Public,
                )),
                _ => access(Resource::from_stored(
                    1,
                    ResourceKind::Image,
                    19,
                    Some(9),
                    None,
                    Visibility::Private,
                )),
            };
            Box::pin(async move { Ok(vec![found]) })
        });
        resources
            .expect_reassign_owner()
            .times(2)
            .withf(|address, owner, parent| {
                *owner == Some(0)
                    && ((address.kind() == ResourceKind::Image && *parent == Some(5))
                        || (address.kind() == ResourceKind::File && *parent == Some(1)))
            })
            .returning(|_, _, _| Box::pin(async { Ok(true) }));
        unit_of_work.resources = resources;

        // Act
        attach(
            &mut unit_of_work,
            &caller()?,
            ResourceRef::new(ResourceKind::Movie, 7),
            Some(0),
            Some(19),
        )
        .await?;

        // Assert: both ownership transfers are asserted by the mock.
        Ok(())
    }

    #[tokio::test]
    async fn a_playlist_cover_is_owned_by_the_playlist_owner() -> Result<(), Box<dyn Error>> {
        // Arrange
        let mut unit_of_work = TestUnitOfWork::default();
        let stored = image(19, 7)?;
        let mut images = MockImageRepository::new();
        images
            .expect_search()
            .times(1)
            .return_once(move |_| Box::pin(async move { Ok(vec![stored]) }));
        unit_of_work.images = images;
        let mut resources = MockResourceRepository::new();
        resources.expect_search().returning(|filter, _| {
            let found = match filter.kind {
                Some(ResourceKind::MusicPlaylist) => access(Resource::from_stored(
                    5,
                    ResourceKind::MusicPlaylist,
                    7,
                    Some(4),
                    None,
                    Visibility::Private,
                )),
                _ => access(Resource::from_stored(
                    1,
                    ResourceKind::Image,
                    19,
                    Some(9),
                    None,
                    Visibility::Private,
                )),
            };
            Box::pin(async move { Ok(vec![found]) })
        });
        resources
            .expect_reassign_owner()
            .times(2)
            .withf(|address, owner, parent| {
                *owner == Some(4)
                    && ((address.kind() == ResourceKind::Image && *parent == Some(5))
                        || (address.kind() == ResourceKind::File && *parent == Some(1)))
            })
            .returning(|_, _, _| Box::pin(async { Ok(true) }));
        unit_of_work.resources = resources;

        // Act
        attach(
            &mut unit_of_work,
            &caller()?,
            ResourceRef::new(ResourceKind::MusicPlaylist, 7),
            Some(4),
            Some(19),
        )
        .await?;

        // Assert: the mock asserts the playlist owner received both rows.
        Ok(())
    }

    #[tokio::test]
    async fn a_second_holder_is_a_conflict() -> Result<(), Box<dyn Error>> {
        // Arrange: the image already holds another resource.
        let mut unit_of_work = TestUnitOfWork::default();
        let stored = image(19, 7)?;
        let mut images = MockImageRepository::new();
        images
            .expect_search()
            .times(1)
            .return_once(move |_| Box::pin(async move { Ok(vec![stored]) }));
        unit_of_work.images = images;
        let mut resources = MockResourceRepository::new();
        resources.expect_search().returning(|filter, _| {
            let found = match filter.kind {
                Some(ResourceKind::Movie) => access(Resource::from_stored(
                    5,
                    ResourceKind::Movie,
                    7,
                    None,
                    None,
                    Visibility::Public,
                )),
                _ => access(Resource::from_stored(
                    1,
                    ResourceKind::Image,
                    19,
                    Some(9),
                    Some(6),
                    Visibility::Private,
                )),
            };
            Box::pin(async move { Ok(vec![found]) })
        });
        resources.expect_reassign_owner().times(0);
        unit_of_work.resources = resources;

        // Act
        let result = attach(
            &mut unit_of_work,
            &caller()?,
            ResourceRef::new(ResourceKind::Movie, 7),
            Some(0),
            Some(19),
        )
        .await;

        // Assert
        assert!(matches!(result, Err(CoverAttachError::Conflict)));
        Ok(())
    }
}
