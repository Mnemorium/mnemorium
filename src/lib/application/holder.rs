//! The resource and holder writes a placement stores.
//!
//! A placed asset belongs to the resource that names it, and that resource is
//! part of the authorization tree. The use cases that create a season, episode,
//! medium or recording, or that attach a video or an audio, call this module so
//! every write stores the same two edges: the holder's resource under its
//! parent, and the asset plus its backing file under the holder.

use crate::domain::NumericID;
use crate::domain::model::{ResourceKind, ResourceRef, Visibility};
use crate::domain::port::{
    IdentityUnitOfWork, NewResource, RepositoryError, ResourceRepository as _,
};

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum HolderError {
    #[error("the asset already has another holder")]
    Conflict,
    #[error("the holder could not be stored: {0}")]
    Unknown(#[source] anyhow::Error),
}

pub(crate) async fn ensure_resource<U>(
    unit_of_work: &mut U,
    holder: ResourceRef,
    parent: ResourceRef,
    visibility: Visibility,
) -> Result<NumericID, HolderError>
where
    U: IdentityUnitOfWork,
{
    if let Some(found) = unit_of_work.resources().find(holder).await.map_err(map)? {
        return Ok(found.resource_id());
    }
    let outcome = unit_of_work
        .resources()
        .create(NewResource {
            auth_parent: Some(parent),
            entity_id: holder.id(),
            kind: holder.kind(),
            owner_id: None,
            visibility,
        })
        .await;
    match outcome {
        Ok(stored) => Ok(stored.resource_id()),
        Err(RepositoryError::AlreadyExist) => unit_of_work
            .resources()
            .find(holder)
            .await
            .map_err(map)?
            .map(|found| found.resource_id())
            .ok_or_else(|| {
                HolderError::Unknown(anyhow::anyhow!("the holder vanished while it was created"))
            }),
        Err(error) => Err(map(error)),
    }
}

pub(crate) async fn adopt_asset<U>(
    unit_of_work: &mut U,
    asset: ResourceRef,
    file_id: NumericID,
    holder_id: NumericID,
    owner_id: Option<NumericID>,
) -> Result<(), HolderError>
where
    U: IdentityUnitOfWork,
{
    let asset_id = unit_of_work
        .resources()
        .find(asset)
        .await
        .map_err(map)?
        .map(|found| found.resource_id())
        .ok_or_else(|| HolderError::Unknown(anyhow::anyhow!("the asset has no stored resource")))?;
    for (address, parent_id) in [
        (asset, holder_id),
        (ResourceRef::new(ResourceKind::File, file_id), asset_id),
    ] {
        let attached = unit_of_work
            .resources()
            .reassign_owner(address, owner_id, Some(parent_id))
            .await
            .map_err(map)?;
        if !attached {
            return Err(HolderError::Unknown(anyhow::anyhow!(
                "the {} has no stored resource",
                address.kind().as_wire()
            )));
        }
    }
    Ok(())
}

fn map(error: RepositoryError) -> HolderError {
    match error {
        RepositoryError::Conflict => HolderError::Conflict,
        RepositoryError::Unknown(source) => HolderError::Unknown(source),
        other @ (RepositoryError::AlreadyExist
        | RepositoryError::ConcurrencyConflict
        | RepositoryError::DataIntegrityViolation
        | RepositoryError::OperationFailed
        | RepositoryError::Timeout
        | RepositoryError::Unavailable) => HolderError::Unknown(other.into()),
    }
}
