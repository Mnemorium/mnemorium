//! The SQLite `Resource` repository adapter.

use std::collections::{HashMap, HashSet};
use std::iter;

use sqlx::{QueryBuilder, Sqlite, Transaction};

use crate::domain::NumericID;
use crate::domain::model::{
    ChildKind, Grant, GrantEffect, MAX_AUTHORIZATION_DEPTH, Principal, RelationSource, Resource,
    ResourceAccess, ResourceKind, ResourceRef, ResourceRelationKind, ResourceRole, Role, User,
    Visibility,
};
use crate::domain::port::{NewResource, RepositoryError, ResourceFilter, ResourceRepository};

use super::error_mapping::stored_data_invalid;
use super::model::{GrantRow, RelationEdgeRow, RelationRow, ResourceRow};
use super::query_filter::push_filter;

const SEARCH_MANY_CHUNK: usize = 1_000;

pub(crate) struct SqlxResourceRepository<'transaction> {
    transaction: &'transaction mut Transaction<'static, Sqlite>,
}

impl<'transaction> SqlxResourceRepository<'transaction> {
    async fn addressed_resources(
        &mut self,
        addresses: &[ResourceRef],
    ) -> Result<Vec<Resource>, RepositoryError> {
        let mut builder = QueryBuilder::<Sqlite>::new("WITH wanted(kind, entity_id) AS (");
        builder.push_values(addresses, |mut row, address| {
            row.push_bind(address.kind().as_wire());
            row.push_bind(address.id());
        });
        builder.push(
            ") SELECT resource.resource_id, resource.kind, resource.entity_id,
                      resource.owner_id, resource.auth_parent_id, resource.visibility
             FROM resource
             JOIN wanted ON wanted.kind = resource.kind AND wanted.entity_id = resource.entity_id",
        );
        let rows = builder
            .build_query_as::<ResourceRow>()
            .fetch_all(&mut **self.transaction)
            .await?;
        rows.iter().map(stored_resource).collect()
    }

    async fn ancestors(&mut self, resource: &Resource) -> Result<Vec<Resource>, RepositoryError> {
        let mut ancestors = Vec::new();
        let mut visited = HashSet::new();
        let mut current = resource.auth_parent_id();
        while let Some(parent_id) = current {
            if ancestors.len() >= MAX_AUTHORIZATION_DEPTH || !visited.insert(parent_id) {
                return Err(stored_data_invalid("resource_chain"));
            }
            let Some(parent) = self.by_id(parent_id).await? else {
                return Err(stored_data_invalid("resource_parent"));
            };
            current = parent.auth_parent_id();
            ancestors.push(parent);
        }
        Ok(ancestors)
    }

    async fn by_id(&mut self, resource_id: NumericID) -> Result<Option<Resource>, RepositoryError> {
        let row = sqlx::query_as::<_, ResourceRow>(
            "SELECT resource_id, kind, entity_id, owner_id, auth_parent_id, visibility
             FROM resource WHERE resource_id = ?1",
        )
        .bind(resource_id)
        .fetch_optional(&mut **self.transaction)
        .await?;
        row.as_ref().map(stored_resource).transpose()
    }

    async fn grants_in_closure(
        &mut self,
        seed_ids: &[NumericID],
        caller: &User,
    ) -> Result<HashMap<NumericID, Vec<Grant>>, RepositoryError> {
        let mut builder = QueryBuilder::<Sqlite>::new("WITH RECURSIVE seeds(resource_id) AS (");
        builder.push_values(seed_ids, |mut row, resource_id| {
            row.push_bind(resource_id);
        });
        builder.push(
            "), closure(resource_id) AS (
                 SELECT resource_id FROM seeds
                 UNION
                 SELECT resource.auth_parent_id
                 FROM resource
                 JOIN closure ON resource.resource_id = closure.resource_id
                 WHERE resource.auth_parent_id IS NOT NULL
             )
             SELECT grant_id, principal_kind, principal_id, principal_role,
                    resource_id, role, child_kind, effect
             FROM grant
             WHERE resource_id IN (SELECT resource_id FROM closure)
               AND (
                   (principal_kind = 'USER' AND principal_id = ",
        );
        builder.push_bind(caller.id());
        builder.push(
            ")
                   OR (principal_kind = 'ROLE' AND principal_role = ",
        );
        builder.push_bind(caller.role().as_wire());
        builder.push(")) ORDER BY grant_id");
        let rows = builder
            .build_query_as::<GrantRow>()
            .fetch_all(&mut **self.transaction)
            .await?;
        let mut grants: HashMap<NumericID, Vec<Grant>> = HashMap::new();
        for row in rows {
            let grant = stored_grant(row)?;
            grants.entry(grant.resource_id()).or_default().push(grant);
        }
        Ok(grants)
    }

    async fn grants_on(
        &mut self,
        resource_ids: &[NumericID],
        caller: &User,
    ) -> Result<Vec<Grant>, RepositoryError> {
        let mut grants = Vec::new();
        for resource_id in resource_ids {
            let rows = sqlx::query_as::<_, GrantRow>(
                "SELECT grant_id, principal_kind, principal_id, principal_role,
                        resource_id, role, child_kind, effect
                 FROM grant
                 WHERE resource_id = ?1
                   AND (
                       (?2 IS NULL AND ?3 IS NULL)
                       OR (?2 IS NOT NULL AND principal_kind = 'USER' AND principal_id = ?2)
                       OR (?3 IS NOT NULL AND principal_kind = 'ROLE' AND principal_role = ?3)
                   )
                 ORDER BY grant_id",
            )
            .bind(resource_id)
            .bind(caller.id())
            .bind(caller.role().as_wire())
            .fetch_all(&mut **self.transaction)
            .await?;
            for row in rows {
                grants.push(stored_grant(row)?);
            }
        }
        Ok(grants)
    }

    async fn matching_resources(
        &mut self,
        filter: &ResourceFilter,
    ) -> Result<Vec<Resource>, RepositoryError> {
        let mut builder = QueryBuilder::<Sqlite>::new(
            "SELECT resource_id, kind, entity_id, owner_id, auth_parent_id, visibility FROM resource",
        );
        push_resource_predicate(&mut builder, filter);
        builder.push(" ORDER BY resource_id");
        let rows = builder
            .build_query_as::<ResourceRow>()
            .fetch_all(&mut **self.transaction)
            .await?;
        rows.iter().map(stored_resource).collect()
    }

    #[must_use]
    pub(crate) fn new(transaction: &'transaction mut Transaction<'static, Sqlite>) -> Self {
        Self { transaction }
    }

    async fn relation_edges(
        &mut self,
        resource_ids: &[NumericID],
    ) -> Result<Vec<RelationEdgeRow>, RepositoryError> {
        let mut builder = QueryBuilder::<Sqlite>::new(
            "SELECT from_resource_id, kind, to_resource_id
             FROM resource_relation WHERE to_resource_id IN (",
        );
        let mut separated = builder.separated(", ");
        for resource_id in resource_ids {
            separated.push_bind(resource_id);
        }
        separated.push_unseparated(") ORDER BY from_resource_id, kind");
        let rows = builder
            .build_query_as::<RelationEdgeRow>()
            .fetch_all(&mut **self.transaction)
            .await?;
        Ok(rows)
    }

    async fn relation_sources(
        &mut self,
        resource: &Resource,
        caller: &User,
    ) -> Result<Vec<RelationSource>, RepositoryError> {
        let rows = sqlx::query_as::<_, RelationRow>(
            "SELECT from_resource_id, kind
             FROM resource_relation WHERE to_resource_id = ?1
             ORDER BY from_resource_id, kind",
        )
        .bind(resource.resource_id())
        .fetch_all(&mut **self.transaction)
        .await?;

        let mut sources = Vec::with_capacity(rows.len());
        for row in rows {
            let kind = ResourceRelationKind::from_wire(&row.kind)
                .ok_or_else(|| stored_data_invalid("resource_relation_kind"))?;
            let Some(container) = self.by_id(row.from_resource_id).await? else {
                return Err(stored_data_invalid("resource_relation_from"));
            };
            let ancestors = self.ancestors(&container).await?;
            let mut ids = Vec::with_capacity(ancestors.len().saturating_add(1));
            ids.push(container.resource_id());
            ids.extend(ancestors.iter().map(Resource::resource_id));
            let grants = self.grants_on(&ids, caller).await?;
            sources.push(RelationSource::new(kind, container, ancestors, grants));
        }
        Ok(sources)
    }

    async fn resolve(
        &mut self,
        address: ResourceRef,
    ) -> Result<Option<NumericID>, RepositoryError> {
        let row = sqlx::query_as::<_, (NumericID,)>(
            "SELECT resource_id FROM resource WHERE kind = ?1 AND entity_id = ?2",
        )
        .bind(address.kind().as_wire())
        .bind(address.id())
        .fetch_optional(&mut **self.transaction)
        .await?;
        Ok(row.map(|(id,)| id))
    }

    async fn resource_closure(
        &mut self,
        seed_ids: &[NumericID],
    ) -> Result<HashMap<NumericID, Resource>, RepositoryError> {
        let mut builder = QueryBuilder::<Sqlite>::new("WITH RECURSIVE seeds(resource_id) AS (");
        builder.push_values(seed_ids, |mut row, resource_id| {
            row.push_bind(resource_id);
        });
        builder.push(
            "), closure(resource_id) AS (
                 SELECT resource_id FROM seeds
                 UNION
                 SELECT resource.auth_parent_id
                 FROM resource
                 JOIN closure ON resource.resource_id = closure.resource_id
                 WHERE resource.auth_parent_id IS NOT NULL
             )
             SELECT resource_id, kind, entity_id, owner_id, auth_parent_id, visibility
             FROM resource
             WHERE resource_id IN (SELECT resource_id FROM closure)",
        );
        let rows = builder
            .build_query_as::<ResourceRow>()
            .fetch_all(&mut **self.transaction)
            .await?;
        let mut closure = HashMap::with_capacity(rows.len());
        for row in &rows {
            let resource = stored_resource(row)?;
            closure.insert(resource.resource_id(), resource);
        }
        Ok(closure)
    }
}

impl ResourceRepository for SqlxResourceRepository<'_> {
    async fn create(&mut self, resource: NewResource) -> Result<Resource, RepositoryError> {
        let parent_id = match resource.auth_parent {
            Some(parent_address) => self.resolve(parent_address).await?,
            None => None,
        };
        let row = sqlx::query_as::<_, ResourceRow>(
            "INSERT INTO resource (kind, entity_id, owner_id, auth_parent_id, visibility)
             VALUES (?1, ?2, ?3, ?4, ?5)
             RETURNING resource_id, kind, entity_id, owner_id, auth_parent_id, visibility",
        )
        .bind(resource.kind.as_wire())
        .bind(resource.entity_id)
        .bind(resource.owner_id)
        .bind(parent_id)
        .bind(resource.visibility.as_wire())
        .fetch_one(&mut **self.transaction)
        .await?;
        stored_resource(&row)
    }

    async fn delete(&mut self, address: ResourceRef) -> Result<bool, RepositoryError> {
        let result = sqlx::query("DELETE FROM resource WHERE kind = ?1 AND entity_id = ?2")
            .bind(address.kind().as_wire())
            .bind(address.id())
            .execute(&mut **self.transaction)
            .await?;
        Ok(result.rows_affected() > 0)
    }

    async fn find(&mut self, address: ResourceRef) -> Result<Option<Resource>, RepositoryError> {
        let row = sqlx::query_as::<_, ResourceRow>(
            "SELECT resource_id, kind, entity_id, owner_id, auth_parent_id, visibility
             FROM resource
             WHERE kind = ?1 AND entity_id = ?2",
        )
        .bind(address.kind().as_wire())
        .bind(address.id())
        .fetch_optional(&mut **self.transaction)
        .await?;
        row.map(|stored| stored_resource(&stored)).transpose()
    }

    async fn reassign_owner(
        &mut self,
        address: ResourceRef,
        owner_id: Option<NumericID>,
        auth_parent_id: Option<NumericID>,
    ) -> Result<bool, RepositoryError> {
        let result = sqlx::query(
            "UPDATE resource SET owner_id = ?1, auth_parent_id = ?2
             WHERE kind = ?3 AND entity_id = ?4",
        )
        .bind(owner_id)
        .bind(auth_parent_id)
        .bind(address.kind().as_wire())
        .bind(address.id())
        .execute(&mut **self.transaction)
        .await?;
        Ok(result.rows_affected() > 0)
    }

    async fn save(
        &mut self,
        resource: Resource,
        grants: &[Grant],
    ) -> Result<Resource, RepositoryError> {
        let row = sqlx::query_as::<_, ResourceRow>(
            "INSERT INTO resource (
                 resource_id, kind, entity_id, owner_id, auth_parent_id, visibility
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT (resource_id) DO UPDATE SET
                 kind = excluded.kind,
                 entity_id = excluded.entity_id,
                 owner_id = excluded.owner_id,
                 auth_parent_id = excluded.auth_parent_id,
                 visibility = excluded.visibility
             RETURNING resource_id, kind, entity_id, owner_id, auth_parent_id, visibility",
        )
        .bind(resource.resource_id())
        .bind(resource.kind().as_wire())
        .bind(resource.entity_id())
        .bind(resource.owner_id())
        .bind(resource.auth_parent_id())
        .bind(resource.visibility().as_wire())
        .fetch_one(&mut **self.transaction)
        .await?;
        let saved = stored_resource(&row)?;
        sqlx::query("DELETE FROM grant WHERE resource_id = ?1 AND principal_kind = 'USER'")
            .bind(saved.resource_id())
            .execute(&mut **self.transaction)
            .await?;
        for grant in grants {
            insert_grant(self.transaction, *grant).await?;
        }
        Ok(saved)
    }

    async fn search(
        &mut self,
        filter: &ResourceFilter,
        caller: &User,
    ) -> Result<Vec<ResourceAccess>, RepositoryError> {
        let resources = self.matching_resources(filter).await?;
        let mut found = Vec::with_capacity(resources.len());
        for resource in resources {
            let ancestors = self.ancestors(&resource).await?;
            let mut ids = Vec::with_capacity(ancestors.len().saturating_add(1));
            ids.push(resource.resource_id());
            ids.extend(ancestors.iter().map(Resource::resource_id));
            let grants = self.grants_on(&ids, caller).await?;
            let relations = self.relation_sources(&resource, caller).await?;
            found.push(ResourceAccess::new(resource, ancestors, grants, relations));
        }
        Ok(found)
    }

    async fn search_many(
        &mut self,
        addresses: &[ResourceRef],
        caller: &User,
    ) -> Result<Vec<ResourceAccess>, RepositoryError> {
        let mut found = Vec::with_capacity(addresses.len());
        for chunk in addresses.chunks(SEARCH_MANY_CHUNK) {
            let matched = self.addressed_resources(chunk).await?;
            let by_address: HashMap<ResourceRef, Resource> = matched
                .into_iter()
                .map(|resource| {
                    (
                        ResourceRef::new(resource.kind(), resource.entity_id()),
                        resource,
                    )
                })
                .collect();
            let ordered: Vec<Resource> = chunk
                .iter()
                .filter_map(|address| by_address.get(address).cloned())
                .collect();
            if ordered.is_empty() {
                continue;
            }

            let matched_ids: Vec<NumericID> = ordered.iter().map(Resource::resource_id).collect();
            let edges = self.relation_edges(&matched_ids).await?;
            let mut seeds = matched_ids;
            seeds.extend(edges.iter().map(|edge| edge.from_resource_id));
            seeds.sort_unstable();
            seeds.dedup();
            let closure = self.resource_closure(&seeds).await?;
            let grants = self.grants_in_closure(&seeds, caller).await?;

            for resource in &ordered {
                let ancestors = ancestors_from(&closure, resource)?;
                let resource_grants = chain_grants(&grants, resource, &ancestors);
                let relations = relation_sources_from(&closure, &grants, &edges, resource)?;
                found.push(ResourceAccess::new(
                    resource.clone(),
                    ancestors,
                    resource_grants,
                    relations,
                ));
            }
        }
        Ok(found)
    }

    async fn set_visibility(
        &mut self,
        address: ResourceRef,
        visibility: Visibility,
    ) -> Result<bool, RepositoryError> {
        let result =
            sqlx::query("UPDATE resource SET visibility = ?1 WHERE kind = ?2 AND entity_id = ?3")
                .bind(visibility.as_wire())
                .bind(address.kind().as_wire())
                .bind(address.id())
                .execute(&mut **self.transaction)
                .await?;
        Ok(result.rows_affected() > 0)
    }
}

pub(crate) async fn insert_grant(
    transaction: &mut Transaction<'static, Sqlite>,
    grant: Grant,
) -> Result<Grant, RepositoryError> {
    let (kind, id, role) = match grant.principal() {
        Principal::Role(role) => ("ROLE", None, Some(role.as_wire())),
        Principal::Root => return Err(RepositoryError::DataIntegrityViolation),
        Principal::User(id) => ("USER", Some(id), None),
    };
    let row = sqlx::query_as::<_, GrantRow>(
        "INSERT INTO grant (
            principal_kind, principal_id, principal_role, resource_id,
            role, child_kind, effect
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
         RETURNING grant_id, principal_kind, principal_id, principal_role,
                   resource_id, role, child_kind, effect",
    )
    .bind(kind)
    .bind(id)
    .bind(role)
    .bind(grant.resource_id())
    .bind(grant.role().as_wire())
    .bind(grant.child_kind().as_wire())
    .bind(grant.effect().as_wire())
    .fetch_one(&mut **transaction)
    .await?;
    stored_grant(row)
}

fn push_resource_predicate(builder: &mut QueryBuilder<Sqlite>, filter: &ResourceFilter) {
    builder.push(" WHERE 1 = 1");
    let mut first = false;
    if let Some(kind) = filter.kind {
        push_filter(&mut first, builder, "kind = ", kind.as_wire());
    }
    if let Some(entity_id) = filter.entity_id {
        push_filter(&mut first, builder, "entity_id = ", entity_id);
    }
    if let Some(owner_id) = filter.owner_id {
        push_filter(&mut first, builder, "owner_id = ", owner_id);
    }
    if let Some(visibility) = filter.visibility {
        push_filter(&mut first, builder, "visibility = ", visibility.as_wire());
    }
    if let Some(resource_id) = filter.resource_id {
        push_filter(&mut first, builder, "resource_id = ", resource_id);
    }
}

fn ancestors_from(
    closure: &HashMap<NumericID, Resource>,
    resource: &Resource,
) -> Result<Vec<Resource>, RepositoryError> {
    let mut ancestors = Vec::new();
    let mut visited = HashSet::new();
    let mut current = resource.auth_parent_id();
    while let Some(parent_id) = current {
        if ancestors.len() >= MAX_AUTHORIZATION_DEPTH || !visited.insert(parent_id) {
            return Err(stored_data_invalid("resource_chain"));
        }
        let Some(parent) = closure.get(&parent_id) else {
            return Err(stored_data_invalid("resource_parent"));
        };
        current = parent.auth_parent_id();
        ancestors.push(parent.clone());
    }
    Ok(ancestors)
}

fn chain_grants(
    grants: &HashMap<NumericID, Vec<Grant>>,
    resource: &Resource,
    ancestors: &[Resource],
) -> Vec<Grant> {
    let mut chain = Vec::new();
    for resource_id in
        iter::once(resource.resource_id()).chain(ancestors.iter().map(Resource::resource_id))
    {
        if let Some(found) = grants.get(&resource_id) {
            chain.extend(found.iter().copied());
        }
    }
    chain
}

fn relation_sources_from(
    closure: &HashMap<NumericID, Resource>,
    grants: &HashMap<NumericID, Vec<Grant>>,
    edges: &[RelationEdgeRow],
    resource: &Resource,
) -> Result<Vec<RelationSource>, RepositoryError> {
    let mut sources = Vec::new();
    for edge in edges
        .iter()
        .filter(|edge| edge.to_resource_id == resource.resource_id())
    {
        let kind = ResourceRelationKind::from_wire(&edge.kind)
            .ok_or_else(|| stored_data_invalid("resource_relation_kind"))?;
        let Some(container) = closure.get(&edge.from_resource_id) else {
            return Err(stored_data_invalid("resource_relation_from"));
        };
        let ancestors = ancestors_from(closure, container)?;
        let container_grants = chain_grants(grants, container, &ancestors);
        sources.push(RelationSource::new(
            kind,
            container.clone(),
            ancestors,
            container_grants,
        ));
    }
    Ok(sources)
}

fn stored_resource(row: &ResourceRow) -> Result<Resource, RepositoryError> {
    let Some(kind) = ResourceKind::from_wire(&row.kind) else {
        return Err(stored_data_invalid("resource_kind"));
    };
    let Some(visibility) = Visibility::from_wire(&row.visibility) else {
        return Err(stored_data_invalid("resource_visibility"));
    };
    Ok(Resource::from_stored(
        row.resource_id,
        kind,
        row.entity_id,
        row.owner_id,
        row.auth_parent_id,
        visibility,
    ))
}

pub(crate) fn stored_grant(row: GrantRow) -> Result<Grant, RepositoryError> {
    let Some(role) = ResourceRole::from_wire(&row.role) else {
        return Err(stored_data_invalid("grant_role"));
    };
    let Some(child_kind) = ChildKind::from_wire(&row.child_kind) else {
        return Err(stored_data_invalid("grant_child_kind"));
    };
    let Some(effect) = GrantEffect::from_wire(&row.effect) else {
        return Err(stored_data_invalid("grant_effect"));
    };
    let principal = match (
        row.principal_kind.as_str(),
        row.principal_id,
        row.principal_role,
    ) {
        ("USER", Some(id), None) => Principal::User(id),
        ("ROLE", None, Some(principal_role)) => {
            let Some(parsed_role) = Role::from_wire(&principal_role) else {
                return Err(stored_data_invalid("grant_principal_role"));
            };
            Principal::Role(parsed_role)
        }
        _ => return Err(stored_data_invalid("grant_principal")),
    };
    Ok(Grant::from_stored(
        row.grant_id,
        principal,
        row.resource_id,
        role,
        child_kind,
        effect,
    ))
}

#[cfg(test)]
mod tests {
    use super::super::SqlxGrantRepository;
    use super::*;
    use crate::domain::model::{
        ChildKind, Grant, GrantEffect, Principal, ResourceRole, Role, User, Visibility,
    };
    use crate::domain::port::GrantRepository as _;
    use crate::infrastructure::outbound::sqlx::test_helpers::begin_transaction;
    use crate::infrastructure::outbound::sqlx::test_helpers::*;
    use rstest::rstest;
    use std::error::Error;
    use std::io;
    use std::time::Duration;
    use tokio::time::timeout;

    #[tokio::test]
    async fn insert_then_load_reads_the_resource_chain_and_grants() -> Result<(), Box<dyn Error>> {
        // Arrange
        let mut transaction = begin_transaction().await?;
        seed_user(&mut transaction, 5).await?;

        // Act
        let created = {
            let mut repository = SqlxResourceRepository::new(&mut transaction);
            repository
                .create(NewResource {
                    auth_parent: Some(ResourceRef::new(ResourceKind::Library, 0)),
                    entity_id: 10,
                    kind: ResourceKind::Gallery,
                    owner_id: Some(5),
                    visibility: Visibility::Private,
                })
                .await?
        };
        let mut grants = SqlxGrantRepository::new(&mut transaction);
        grants
            .save_grant(Grant::try_new(
                Principal::User(5),
                created.resource_id(),
                ResourceRole::Viewer,
                ChildKind::All,
                GrantEffect::Allow,
            )?)
            .await?;
        let mut repository = SqlxResourceRepository::new(&mut transaction);
        let caller = User::try_new(5, "user5".to_owned(), None, 5, Role::Standard)?;
        let found = repository
            .search(
                &ResourceFilter {
                    entity_id: Some(10),
                    kind: Some(ResourceKind::Gallery),
                    ..ResourceFilter::default()
                },
                &caller,
            )
            .await?;

        // Assert
        let access = found
            .into_iter()
            .next()
            .ok_or_else(|| io::Error::other("the gallery resource must resolve"))?;
        assert_eq!(access.resource().kind(), ResourceKind::Gallery);
        assert_eq!(access.ancestors().len(), 2);
        assert_eq!(access.grants().len(), 1);
        Ok(())
    }

    #[tokio::test]
    async fn set_visibility_replaces_the_stored_tier() -> Result<(), Box<dyn Error>> {
        // Arrange
        let mut transaction = begin_transaction().await?;
        seed_user(&mut transaction, 5).await?;
        {
            let mut repository = SqlxResourceRepository::new(&mut transaction);
            repository
                .create(NewResource {
                    auth_parent: Some(ResourceRef::new(ResourceKind::Library, 0)),
                    entity_id: 10,
                    kind: ResourceKind::Gallery,
                    owner_id: Some(5),
                    visibility: Visibility::Private,
                })
                .await?;
        }

        // Act
        let updated = {
            let mut repository = SqlxResourceRepository::new(&mut transaction);
            repository
                .set_visibility(
                    ResourceRef::new(ResourceKind::Gallery, 10),
                    Visibility::Public,
                )
                .await?
        };
        let missing = {
            let mut repository = SqlxResourceRepository::new(&mut transaction);
            repository
                .set_visibility(
                    ResourceRef::new(ResourceKind::Gallery, 99),
                    Visibility::Public,
                )
                .await?
        };

        // Assert
        assert!(updated);
        assert!(!missing);
        let caller = User::try_new(5, "user5".to_owned(), None, 5, Role::Standard)?;
        let mut repository = SqlxResourceRepository::new(&mut transaction);
        let found = repository
            .search(
                &ResourceFilter {
                    entity_id: Some(10),
                    kind: Some(ResourceKind::Gallery),
                    ..ResourceFilter::default()
                },
                &caller,
            )
            .await?;
        let access = found
            .into_iter()
            .next()
            .ok_or_else(|| io::Error::other("the gallery resource must resolve"))?;
        assert_eq!(access.resource().visibility(), Visibility::Public);
        Ok(())
    }

    #[tokio::test]
    async fn set_visibility_syncs_the_entity_flags() -> Result<(), Box<dyn Error>> {
        // Arrange
        let mut transaction = begin_transaction().await?;
        seed_user(&mut transaction, 5).await?;
        seed_gallery_v2(&mut transaction, 10, 5).await?;
        seed_playlist(&mut transaction, 20, "Mine", 5, false).await?;
        {
            let mut repository = SqlxResourceRepository::new(&mut transaction);
            repository
                .create(NewResource {
                    auth_parent: Some(ResourceRef::new(ResourceKind::Library, 0)),
                    entity_id: 10,
                    kind: ResourceKind::Gallery,
                    owner_id: Some(5),
                    visibility: Visibility::Private,
                })
                .await?;
            repository
                .create(NewResource {
                    auth_parent: None,
                    entity_id: 20,
                    kind: ResourceKind::MusicPlaylist,
                    owner_id: Some(5),
                    visibility: Visibility::Private,
                })
                .await?;
        }

        // Act
        {
            let mut repository = SqlxResourceRepository::new(&mut transaction);
            repository
                .set_visibility(
                    ResourceRef::new(ResourceKind::Gallery, 10),
                    Visibility::Public,
                )
                .await?;
            repository
                .set_visibility(
                    ResourceRef::new(ResourceKind::MusicPlaylist, 20),
                    Visibility::Public,
                )
                .await?;
            repository
                .set_visibility(
                    ResourceRef::new(ResourceKind::Gallery, 0),
                    Visibility::Private,
                )
                .await?;
        }

        // Assert
        let gallery: (bool,) =
            sqlx::query_as("SELECT is_public FROM gallery WHERE gallery_id = 10")
                .fetch_one(&mut *transaction)
                .await?;
        let playlist: (bool,) =
            sqlx::query_as("SELECT is_public FROM music_playlist WHERE music_playlist_id = 20")
                .fetch_one(&mut *transaction)
                .await?;
        let default_gallery: (bool,) =
            sqlx::query_as("SELECT is_public FROM gallery WHERE gallery_id = 0")
                .fetch_one(&mut *transaction)
                .await?;
        assert!(
            gallery.0,
            "the gallery flag mirrors the resource visibility"
        );
        assert!(
            playlist.0,
            "the playlist flag mirrors the resource visibility"
        );
        assert!(
            default_gallery.0,
            "the seeded default gallery keeps its immutable flag"
        );
        Ok(())
    }

    #[tokio::test]
    async fn an_asset_holder_is_set_once_and_cannot_move() -> Result<(), Box<dyn Error>> {
        // Arrange: an orphan image is created with no holder.
        let mut transaction = begin_transaction().await?;
        seed_user(&mut transaction, 1).await?;
        seed_image_file(&mut transaction, 1).await?;
        seed_image(&mut transaction, 10, 1).await?;
        let orphan = {
            let mut repository = SqlxResourceRepository::new(&mut transaction);
            repository
                .create(NewResource {
                    auth_parent: None,
                    entity_id: 10,
                    kind: ResourceKind::Image,
                    owner_id: Some(1),
                    visibility: Visibility::Private,
                })
                .await?
        };

        // Act
        let adopted = {
            let mut repository = SqlxResourceRepository::new(&mut transaction);
            repository
                .reassign_owner(ResourceRef::new(ResourceKind::Image, 10), Some(1), Some(2))
                .await?
        };
        let moved = {
            let mut repository = SqlxResourceRepository::new(&mut transaction);
            repository
                .reassign_owner(ResourceRef::new(ResourceKind::Image, 10), Some(1), Some(1))
                .await
        };
        let detached = {
            let mut repository = SqlxResourceRepository::new(&mut transaction);
            repository
                .reassign_owner(ResourceRef::new(ResourceKind::Image, 10), Some(1), None)
                .await?
        };

        // Assert
        assert_eq!(orphan.auth_parent_id(), None);
        assert!(adopted);
        assert!(detached);
        assert!(moved.is_err(), "a holder must not move to another one");
        Ok(())
    }

    #[tokio::test]
    async fn a_second_catalogue_cover_referrer_is_refused() -> Result<(), Box<dyn Error>> {
        // Arrange: a movie already names the image as its cover.
        let mut transaction = begin_transaction().await?;
        seed_user(&mut transaction, 1).await?;
        seed_image_file(&mut transaction, 1).await?;
        seed_image(&mut transaction, 10, 1).await?;
        seed_video_file(&mut transaction, 2).await?;
        seed_video(&mut transaction, 1, 2, 10).await?;
        sqlx::query(
            "INSERT INTO movie (
                movie_id, name, plot, country_of_origin, release_date, video_id, cover_image_id
             ) VALUES (1, 'Film', 'A plot', 'US', '1990-04-08', 1, 10)",
        )
        .execute(&mut *transaction)
        .await?;

        // Act: a series names the same image.
        let result = sqlx::query(
            "INSERT INTO series (
                series_id, name, plot, country_of_origin, first_air_date, cover_image_id
             ) VALUES (1, 'Show', 'A plot', 'US', '1990-04-08', 10)",
        )
        .execute(&mut *transaction)
        .await;

        // Assert
        assert!(result.is_err(), "an image backs one catalogue cover");
        Ok(())
    }

    #[tokio::test]
    async fn the_backfill_keeps_one_catalogue_cover_referrer() -> Result<(), Box<dyn Error>> {
        // Arrange
        let pool = sqlx::sqlite::SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await?;
        let mut migrator = sqlx::migrate!("./migrations");
        let authorization = 20_261_111_090_000i64;
        let earlier = migrator
            .migrations
            .iter()
            .filter(|migration| migration.version < authorization)
            .cloned()
            .collect::<Vec<_>>();
        migrator.migrations = std::borrow::Cow::Owned(earlier);
        migrator.run(&pool).await?;
        seed_media(&pool).await?;
        sqlx::query("INSERT INTO credential (credential_id, password_hash) VALUES (0, 'root')")
            .execute(&pool)
            .await?;
        sqlx::query(
            "INSERT INTO user (user_id, role, username, email, credential_id)
             VALUES (0, 'ADMIN', 'root', NULL, 0)",
        )
        .execute(&pool)
        .await?;
        sqlx::query(
            "INSERT INTO movie (
                movie_id, name, plot, country_of_origin, release_date, video_id, cover_image_id
             ) VALUES (1, 'Film', 'A plot', 'US', '1990-04-08', 1, 1)",
        )
        .execute(&pool)
        .await?;
        sqlx::query(
            "INSERT INTO series (
                series_id, name, plot, country_of_origin, first_air_date, cover_image_id
             ) VALUES (1, 'Show', 'A plot', 'US', '1990-04-08', 1)",
        )
        .execute(&pool)
        .await?;

        // Act
        sqlx::raw_sql(include_str!(
            "../../../../../migrations/20261111090000_create_authorization_resource.up.sql"
        ))
        .execute(&pool)
        .await?;

        // Assert: the movie keeps the image and the series is cleared.
        let movie: (Option<i64>,) =
            sqlx::query_as("SELECT cover_image_id FROM movie WHERE movie_id = 1")
                .fetch_one(&pool)
                .await?;
        let series: (Option<i64>,) =
            sqlx::query_as("SELECT cover_image_id FROM series WHERE series_id = 1")
                .fetch_one(&pool)
                .await?;
        let image: (Option<i64>, Option<i64>) = sqlx::query_as(
            "SELECT owner_id, auth_parent_id FROM resource
             WHERE kind = 'IMAGE' AND entity_id = 1",
        )
        .fetch_one(&pool)
        .await?;
        let movie_resource: (i64,) = sqlx::query_as(
            "SELECT resource_id FROM resource WHERE kind = 'MOVIE' AND entity_id = 1",
        )
        .fetch_one(&pool)
        .await?;
        assert_eq!(movie.0, Some(1));
        assert_eq!(series.0, None);
        assert_eq!(image, (Some(0), Some(movie_resource.0)));

        // Assert
        let second = sqlx::query("UPDATE series SET cover_image_id = 1 WHERE series_id = 1")
            .execute(&pool)
            .await;
        assert!(second.is_err());
        Ok(())
    }

    #[tokio::test]
    async fn a_duplicate_address_returns_already_exist() -> Result<(), Box<dyn Error>> {
        // Arrange
        let mut transaction = begin_transaction().await?;
        let mut repository = SqlxResourceRepository::new(&mut transaction);
        let new_resource = || NewResource {
            auth_parent: Some(ResourceRef::new(ResourceKind::Library, 0)),
            entity_id: 10,
            kind: ResourceKind::Gallery,
            owner_id: None,
            visibility: Visibility::Private,
        };
        repository.create(new_resource()).await?;

        // Act
        let result = repository.create(new_resource()).await;

        // Assert
        assert!(matches!(result, Err(RepositoryError::AlreadyExist)));
        Ok(())
    }

    #[tokio::test]
    async fn delete_removes_the_addressed_resource() -> Result<(), Box<dyn Error>> {
        // Arrange
        let mut transaction = begin_transaction().await?;
        seed_user(&mut transaction, 5).await?;
        {
            let mut repository = SqlxResourceRepository::new(&mut transaction);
            repository
                .create(NewResource {
                    auth_parent: Some(ResourceRef::new(ResourceKind::Library, 0)),
                    entity_id: 10,
                    kind: ResourceKind::Gallery,
                    owner_id: Some(5),
                    visibility: Visibility::Private,
                })
                .await?;
        }

        // Act
        let deleted = {
            let mut repository = SqlxResourceRepository::new(&mut transaction);
            repository
                .delete(ResourceRef::new(ResourceKind::Gallery, 10))
                .await?
        };
        let missing = {
            let mut repository = SqlxResourceRepository::new(&mut transaction);
            repository
                .delete(ResourceRef::new(ResourceKind::Gallery, 11))
                .await?
        };

        // Assert
        assert!(deleted, "the stored resource must be removed");
        assert!(!missing, "an absent resource is a valid no-match outcome");
        let mut repository = SqlxResourceRepository::new(&mut transaction);
        let caller = User::try_new(5, "user5".to_owned(), None, 5, Role::Standard)?;
        let found = repository
            .search(
                &ResourceFilter {
                    entity_id: Some(10),
                    kind: Some(ResourceKind::Gallery),
                    ..ResourceFilter::default()
                },
                &caller,
            )
            .await?;
        assert!(found.is_empty(), "the removed resource must not be found");
        Ok(())
    }

    #[tokio::test]
    async fn reassign_owner_moves_the_resource_to_the_new_owner() -> Result<(), Box<dyn Error>> {
        // Arrange
        let mut transaction = begin_transaction().await?;
        seed_user(&mut transaction, 5).await?;
        seed_user(&mut transaction, 0).await?;
        let created = {
            let mut repository = SqlxResourceRepository::new(&mut transaction);
            repository
                .create(NewResource {
                    auth_parent: None,
                    entity_id: 10,
                    kind: ResourceKind::File,
                    owner_id: Some(5),
                    visibility: Visibility::Private,
                })
                .await?
        };
        let parent = {
            let mut repository = SqlxResourceRepository::new(&mut transaction);
            repository
                .create(NewResource {
                    auth_parent: None,
                    entity_id: 0,
                    kind: ResourceKind::User,
                    owner_id: None,
                    visibility: Visibility::Private,
                })
                .await?
        };

        // Act
        let moved = {
            let mut repository = SqlxResourceRepository::new(&mut transaction);
            repository
                .reassign_owner(
                    ResourceRef::new(ResourceKind::File, 10),
                    Some(0),
                    Some(parent.resource_id()),
                )
                .await?
        };
        let missing = {
            let mut repository = SqlxResourceRepository::new(&mut transaction);
            repository
                .reassign_owner(
                    ResourceRef::new(ResourceKind::File, 11),
                    Some(0),
                    Some(parent.resource_id()),
                )
                .await?
        };

        // Assert
        assert!(moved, "the stored file resource must move to the new owner");
        assert!(!missing, "an absent resource is a valid no-match outcome");
        let mut repository = SqlxResourceRepository::new(&mut transaction);
        let caller = User::try_new(0, "root".to_owned(), None, 0, Role::Admin)?;
        let found = repository
            .search(
                &ResourceFilter {
                    entity_id: Some(created.entity_id()),
                    kind: Some(ResourceKind::File),
                    ..ResourceFilter::default()
                },
                &caller,
            )
            .await?;
        assert_eq!(
            found
                .first()
                .and_then(|access| access.resource().owner_id()),
            Some(0)
        );
        assert_eq!(
            found
                .first()
                .and_then(|access| access.resource().auth_parent_id()),
            Some(parent.resource_id())
        );
        Ok(())
    }

    #[rstest]
    #[case::kind_and_entity(ResourceFilter {
        kind: Some(ResourceKind::Gallery),
        entity_id: Some(1_010),
        ..ResourceFilter::default()
    })]
    #[case::resource_id(ResourceFilter {
        resource_id: Some(1),
        ..ResourceFilter::default()
    })]
    #[tokio::test]
    async fn the_authorization_lookup_seeks_instead_of_scanning(
        #[case] filter: ResourceFilter,
    ) -> Result<(), Box<dyn Error>> {
        // Arrange: a table the planner has no reason to scan, and no `ANALYZE`
        let mut transaction = begin_transaction().await?;
        sqlx::query(
            "WITH RECURSIVE seed(entity_id) AS (
                 SELECT 1000
                 UNION ALL
                 SELECT entity_id + 1 FROM seed WHERE entity_id < 1499
             )
             INSERT INTO resource (kind, entity_id, owner_id, visibility)
             SELECT 'GALLERY', entity_id, NULL, 'PRIVATE' FROM seed",
        )
        .execute(&mut *transaction)
        .await?;

        // Act
        let mut builder = QueryBuilder::<Sqlite>::new(
            "EXPLAIN QUERY PLAN
             SELECT resource_id, kind, entity_id, owner_id, auth_parent_id, visibility
             FROM resource",
        );
        push_resource_predicate(&mut builder, &filter);
        let plan = builder
            .build_query_as::<(i64, i64, i64, String)>()
            .fetch_all(&mut *transaction)
            .await?;
        let details: Vec<&str> = plan.iter().map(|row| row.3.as_str()).collect();

        // Assert
        assert!(
            details
                .iter()
                .any(|detail| detail.starts_with("SEARCH resource USING")),
            "an equality filter must seek, not scan: {filter:?} → {details:?}"
        );
        assert!(
            !details
                .iter()
                .any(|detail| detail.contains("SCAN resource")),
            "a scan of `resource` decides every authorization: {filter:?} → {details:?}"
        );
        Ok(())
    }

    fn access_shape(
        access: &ResourceAccess,
    ) -> (NumericID, Vec<NumericID>, Vec<NumericID>, Vec<NumericID>) {
        (
            access.resource().resource_id(),
            access
                .ancestors()
                .iter()
                .map(Resource::resource_id)
                .collect(),
            access.grants().iter().map(Grant::id).collect(),
            access
                .relations()
                .iter()
                .map(|source| source.container().resource_id())
                .collect(),
        )
    }

    #[tokio::test]
    async fn the_batched_read_matches_the_row_by_row_read() -> Result<(), Box<dyn Error>> {
        // Arrange: a gallery under the seeded library, a grant on it, and a
        let mut transaction = begin_transaction().await?;
        seed_user(&mut transaction, 5).await?;
        let mut repository = SqlxResourceRepository::new(&mut transaction);
        let gallery = repository
            .create(NewResource {
                auth_parent: Some(ResourceRef::new(ResourceKind::Library, 0)),
                entity_id: 10,
                kind: ResourceKind::Gallery,
                owner_id: Some(5),
                visibility: Visibility::Private,
            })
            .await?;
        let container = repository
            .create(NewResource {
                auth_parent: Some(ResourceRef::new(ResourceKind::Library, 0)),
                entity_id: 20,
                kind: ResourceKind::MusicPlaylist,
                owner_id: Some(5),
                visibility: Visibility::Private,
            })
            .await?;
        SqlxGrantRepository::new(&mut transaction)
            .save_grant(Grant::try_new(
                Principal::User(5),
                gallery.resource_id(),
                ResourceRole::Viewer,
                ChildKind::All,
                GrantEffect::Allow,
            )?)
            .await?;
        sqlx::query(
            "INSERT INTO resource_relation (from_resource_id, to_resource_id, kind)
             VALUES (?1, ?2, 'PLAYLIST_ENTRY')",
        )
        .bind(container.resource_id())
        .bind(gallery.resource_id())
        .execute(&mut *transaction)
        .await?;
        let caller = User::try_new(5, "user5".to_owned(), None, 5, Role::Standard)?;
        let address = ResourceRef::new(ResourceKind::Gallery, 10);

        // Act
        let by_row = {
            let mut row_repository = SqlxResourceRepository::new(&mut transaction);
            row_repository
                .search(
                    &ResourceFilter {
                        entity_id: Some(10),
                        kind: Some(ResourceKind::Gallery),
                        ..ResourceFilter::default()
                    },
                    &caller,
                )
                .await?
        };
        let batched = {
            let mut batch_repository = SqlxResourceRepository::new(&mut transaction);
            batch_repository.search_many(&[address], &caller).await?
        };

        // Assert
        assert_eq!(by_row.len(), 1);
        assert_eq!(batched.len(), 1);
        assert_eq!(
            batched.first().map(access_shape),
            by_row.first().map(access_shape),
            "the batched read must decide exactly what the row-by-row read decides"
        );
        Ok(())
    }

    #[tokio::test]
    async fn the_batched_read_keeps_the_caller_order_and_omits_a_missing_address()
    -> Result<(), Box<dyn Error>> {
        // Arrange
        let mut transaction = begin_transaction().await?;
        seed_user(&mut transaction, 5).await?;
        let mut repository = SqlxResourceRepository::new(&mut transaction);
        repository
            .create(NewResource {
                auth_parent: None,
                entity_id: 10,
                kind: ResourceKind::Gallery,
                owner_id: Some(5),
                visibility: Visibility::Private,
            })
            .await?;
        repository
            .create(NewResource {
                auth_parent: None,
                entity_id: 11,
                kind: ResourceKind::Gallery,
                owner_id: Some(5),
                visibility: Visibility::Private,
            })
            .await?;
        let caller = User::try_new(5, "user5".to_owned(), None, 5, Role::Standard)?;

        // Act
        let batched = repository
            .search_many(
                &[
                    ResourceRef::new(ResourceKind::Gallery, 11),
                    ResourceRef::new(ResourceKind::Gallery, 999),
                    ResourceRef::new(ResourceKind::Gallery, 10),
                ],
                &caller,
            )
            .await?;

        // Assert
        assert_eq!(
            batched
                .iter()
                .map(|access| access.resource().entity_id())
                .collect::<Vec<_>>(),
            vec![11, 10],
            "results follow the caller's order, and a missing resource is absent"
        );
        Ok(())
    }

    #[tokio::test]
    async fn find_returns_the_stored_resource_and_none_for_an_unknown_address()
    -> Result<(), Box<dyn Error>> {
        // Arrange
        let mut transaction = begin_transaction().await?;
        seed_user(&mut transaction, 5).await?;
        let created = {
            let mut repository = SqlxResourceRepository::new(&mut transaction);
            repository
                .create(NewResource {
                    auth_parent: None,
                    entity_id: 10,
                    kind: ResourceKind::Gallery,
                    owner_id: Some(5),
                    visibility: Visibility::Private,
                })
                .await?
        };

        // Act
        let found = {
            let mut repository = SqlxResourceRepository::new(&mut transaction);
            repository
                .find(ResourceRef::new(ResourceKind::Gallery, 10))
                .await?
        };
        let missing = {
            let mut repository = SqlxResourceRepository::new(&mut transaction);
            repository
                .find(ResourceRef::new(ResourceKind::Gallery, 11))
                .await?
        };

        // Assert
        assert_eq!(
            found.map(|resource| resource.resource_id()),
            Some(created.resource_id())
        );
        assert!(missing.is_none());
        Ok(())
    }

    // proves: SCN-AUTHORIZATION-004-A — Boundary
    // proves: SCN-AUTHORIZATION-004-B — Boundary
    #[tokio::test]
    async fn resource_repository_search_stops_at_the_thirty_second_edge()
    -> Result<(), Box<dyn Error>> {
        // Arrange: the root at 1 carries the only grant and a 33-gallery chain hangs below it.
        let mut transaction = begin_transaction().await?;
        seed_user(&mut transaction, 5).await?;
        sqlx::query(
            "WITH RECURSIVE chain(step, resource_id) AS (
                 SELECT 1, 1001
                 UNION ALL
                 SELECT step + 1, resource_id + 1 FROM chain WHERE step < 33
             )
             INSERT INTO resource (resource_id, kind, entity_id, owner_id, auth_parent_id, visibility)
             SELECT resource_id, 'GALLERY', resource_id, NULL, NULL, 'PRIVATE' FROM chain",
        )
        .execute(&mut *transaction)
        .await?;
        sqlx::query(
            "UPDATE resource
             SET auth_parent_id = CASE WHEN resource_id = 1001 THEN 1 ELSE resource_id - 1 END
             WHERE resource_id BETWEEN 1001 AND 1033",
        )
        .execute(&mut *transaction)
        .await?;
        sqlx::query(
            "INSERT INTO grant (principal_kind, principal_id, resource_id, role, child_kind, effect)
             VALUES ('USER', 5, 1, 'VIEWER', 'ALL', 'ALLOW')",
        )
        .execute(&mut *transaction)
        .await?;
        let caller = User::try_new(5, "user5".to_owned(), None, 5, Role::Standard)?;

        // Act
        let admitted = {
            let mut repository = SqlxResourceRepository::new(&mut transaction);
            repository
                .search(
                    &ResourceFilter {
                        entity_id: Some(1032),
                        kind: Some(ResourceKind::Gallery),
                        ..ResourceFilter::default()
                    },
                    &caller,
                )
                .await?
        };
        let refused = {
            let mut repository = SqlxResourceRepository::new(&mut transaction);
            repository
                .search(
                    &ResourceFilter {
                        entity_id: Some(1033),
                        kind: Some(ResourceKind::Gallery),
                        ..ResourceFilter::default()
                    },
                    &caller,
                )
                .await
        };

        // Assert: the 32nd edge reaches the instance root and the grant stored on it...
        let deepest = admitted
            .into_iter()
            .next()
            .ok_or_else(|| io::Error::other("the 32nd resource must resolve"))?;
        assert_eq!(
            deepest.ancestors().len(),
            32,
            "unexpected depth, got: {deepest:?}"
        );
        assert_eq!(
            deepest.ancestors().last().map(Resource::kind),
            Some(ResourceKind::Instance),
            "the 32nd edge must reach the instance root"
        );
        assert_eq!(
            deepest.grants().len(),
            1,
            "the only allowing grant sits on the instance root, got: {deepest:?}"
        );
        // Assert: the 33rd edge is refused, and the application maps that failed read to a denial.
        assert!(
            matches!(refused, Err(RepositoryError::DataIntegrityViolation)),
            "the walk must stop at the 32nd edge and deny, got: {refused:?}"
        );
        Ok(())
    }

    // proves: SCN-AUTHORIZATION-004-C — Boundary
    #[tokio::test]
    async fn resource_repository_search_terminates_on_a_cycled_chain() -> Result<(), Box<dyn Error>>
    {
        // Arrange: two galleries whose authorization parents name each other.
        let mut transaction = begin_transaction().await?;
        seed_user(&mut transaction, 5).await?;
        sqlx::query(
            "INSERT INTO resource (resource_id, kind, entity_id, owner_id, auth_parent_id, visibility)
             VALUES (3001, 'GALLERY', 3001, NULL, NULL, 'PRIVATE'),
                    (3002, 'GALLERY', 3002, NULL, NULL, 'PRIVATE')",
        )
        .execute(&mut *transaction)
        .await?;
        sqlx::query(
            "UPDATE resource
             SET auth_parent_id = CASE resource_id WHEN 3001 THEN 3002 ELSE 3001 END
             WHERE resource_id IN (3001, 3002)",
        )
        .execute(&mut *transaction)
        .await?;
        let caller = User::try_new(5, "user5".to_owned(), None, 5, Role::Standard)?;
        let filter = ResourceFilter {
            entity_id: Some(3001),
            kind: Some(ResourceKind::Gallery),
            ..ResourceFilter::default()
        };
        let addresses = [ResourceRef::new(ResourceKind::Gallery, 3001)];

        // Act: both walks must return instead of spinning on the cycle.
        let walked = {
            let mut repository = SqlxResourceRepository::new(&mut transaction);
            let walk = repository.search(&filter, &caller);
            timeout(Duration::from_secs(5), walk)
                .await
                .map_err(|_| io::Error::other("the walk must return"))?
        };
        let batched = {
            let mut repository = SqlxResourceRepository::new(&mut transaction);
            let batch = repository.search_many(&addresses, &caller);
            timeout(Duration::from_secs(5), batch)
                .await
                .map_err(|_| io::Error::other("the batched walk must return"))?
        };

        // Assert: each resource is visited once and the second visit is refused.
        assert!(
            matches!(walked, Err(RepositoryError::DataIntegrityViolation)),
            "the row-by-row walk must refuse a second visit, got: {walked:?}"
        );
        assert!(
            matches!(batched, Err(RepositoryError::DataIntegrityViolation)),
            "the batched walk must refuse a second visit, got: {batched:?}"
        );
        Ok(())
    }
}
