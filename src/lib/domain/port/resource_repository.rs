//! The `ResourceRepository` port.

use std::future::Future;

use crate::domain::NumericID;
use crate::domain::model::{
    Grant, Resource, ResourceAccess, ResourceKind, ResourceRef, User, Visibility,
};
use crate::domain::port::RepositoryError;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct ResourceFilter {
    pub entity_id: Option<NumericID>,
    pub kind: Option<ResourceKind>,
    pub owner_id: Option<NumericID>,
    pub resource_id: Option<NumericID>,
    pub visibility: Option<Visibility>,
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait ResourceRepository: Send + Sync {
    fn create(
        &mut self,
        resource: NewResource,
    ) -> impl Future<Output = Result<Resource, RepositoryError>> + Send;

    fn delete(
        &mut self,
        address: ResourceRef,
    ) -> impl Future<Output = Result<bool, RepositoryError>> + Send;

    fn find(
        &mut self,
        address: ResourceRef,
    ) -> impl Future<Output = Result<Option<Resource>, RepositoryError>> + Send;

    fn reassign_owner(
        &mut self,
        address: ResourceRef,
        owner_id: Option<NumericID>,
        auth_parent_id: Option<NumericID>,
    ) -> impl Future<Output = Result<bool, RepositoryError>> + Send;

    fn save(
        &mut self,
        resource: Resource,
        grants: &[Grant],
    ) -> impl Future<Output = Result<Resource, RepositoryError>> + Send;

    fn search(
        &mut self,
        filter: &ResourceFilter,
        caller: &User,
    ) -> impl Future<Output = Result<Vec<ResourceAccess>, RepositoryError>> + Send;

    fn search_many(
        &mut self,
        addresses: &[ResourceRef],
        caller: &User,
    ) -> impl Future<Output = Result<Vec<ResourceAccess>, RepositoryError>> + Send;

    fn set_visibility(
        &mut self,
        address: ResourceRef,
        visibility: Visibility,
    ) -> impl Future<Output = Result<bool, RepositoryError>> + Send;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct NewResource {
    pub auth_parent: Option<ResourceRef>,
    pub entity_id: NumericID,
    pub kind: ResourceKind,
    pub owner_id: Option<NumericID>,
    pub visibility: Visibility,
}

#[cfg(test)]
impl<T: ResourceRepository + ?Sized> ResourceRepository for &mut T {
    fn create(
        &mut self,
        resource: NewResource,
    ) -> impl Future<Output = Result<Resource, RepositoryError>> + Send {
        (**self).create(resource)
    }

    fn delete(
        &mut self,
        address: ResourceRef,
    ) -> impl Future<Output = Result<bool, RepositoryError>> + Send {
        (**self).delete(address)
    }

    fn find(
        &mut self,
        address: ResourceRef,
    ) -> impl Future<Output = Result<Option<Resource>, RepositoryError>> + Send {
        (**self).find(address)
    }

    fn reassign_owner(
        &mut self,
        address: ResourceRef,
        owner_id: Option<NumericID>,
        auth_parent_id: Option<NumericID>,
    ) -> impl Future<Output = Result<bool, RepositoryError>> + Send {
        (**self).reassign_owner(address, owner_id, auth_parent_id)
    }

    fn save(
        &mut self,
        resource: Resource,
        grants: &[Grant],
    ) -> impl Future<Output = Result<Resource, RepositoryError>> + Send {
        (**self).save(resource, grants)
    }

    fn search(
        &mut self,
        filter: &ResourceFilter,
        caller: &User,
    ) -> impl Future<Output = Result<Vec<ResourceAccess>, RepositoryError>> + Send {
        (**self).search(filter, caller)
    }

    fn search_many(
        &mut self,
        addresses: &[ResourceRef],
        caller: &User,
    ) -> impl Future<Output = Result<Vec<ResourceAccess>, RepositoryError>> + Send {
        (**self).search_many(addresses, caller)
    }

    fn set_visibility(
        &mut self,
        address: ResourceRef,
        visibility: Visibility,
    ) -> impl Future<Output = Result<bool, RepositoryError>> + Send {
        (**self).set_visibility(address, visibility)
    }
}
