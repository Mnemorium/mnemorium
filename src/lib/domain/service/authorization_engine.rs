//! The authorization decision engine.
//!
//! This is a pure domain service: it receives the caller, the addressed
//! resource, its authorization-parent chain, the matching grants and the
//! relation containers that reference it, and returns a decision with its
//! explanation. It holds no I/O and no port; loading the access bundle,
//! emitting the `authz_failed` event and mapping the denial belong to the
//! application layer.

use std::iter;

use crate::domain::NumericID;
use crate::domain::model::{
    Action, ChildKind, Grant, GrantEffect, Resource, ResourceAccess, ResourceKind, ResourceRef,
    ResourceRole, User, Visibility,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) enum Reason {
    Default,
    Deny,
    Grant,
    OwnAccount,
    Owner,
    Relation,
    Root,
    Upload,
    Visibility,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Explanation {
    allowed: bool,
    auth_path: Vec<ResourceRef>,
    denied_by: Option<NumericID>,
    matched: Vec<NumericID>,
    reason: Reason,
    visibility: Visibility,
}

impl Reason {
    #[must_use]
    pub(crate) fn as_wire(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Deny => "deny",
            Self::Grant => "grant",
            Self::OwnAccount => "own_account",
            Self::Owner => "owner",
            Self::Relation => "relation",
            Self::Root => "root",
            Self::Upload => "upload",
            Self::Visibility => "visibility",
        }
    }
}

impl Explanation {
    #[must_use]
    pub(crate) fn allowed(&self) -> bool {
        self.allowed
    }

    #[must_use]
    pub(crate) fn auth_path(&self) -> &[ResourceRef] {
        &self.auth_path
    }

    #[must_use]
    pub(crate) fn denied_by(&self) -> Option<NumericID> {
        self.denied_by
    }

    #[must_use]
    pub(crate) fn matched(&self) -> &[NumericID] {
        &self.matched
    }

    #[must_use]
    pub(crate) fn reason(&self) -> Reason {
        self.reason
    }

    #[must_use]
    pub(crate) fn visibility(&self) -> Visibility {
        self.visibility
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Decision {
    explanation: Explanation,
}

impl Decision {
    #[must_use]
    pub(crate) fn explanation(&self) -> &Explanation {
        &self.explanation
    }

    #[must_use]
    pub(crate) fn is_allowed(&self) -> bool {
        self.explanation.allowed
    }
}

#[derive(Debug)]
#[non_exhaustive]
pub(crate) struct Authorization;

impl Authorization {
    #[must_use]
    pub(crate) fn authorize(
        caller: &User,
        access: &ResourceAccess,
        action: Action,
        child_kind: Option<ChildKind>,
    ) -> Decision {
        Self::evaluate(caller, access, action, child_kind, true)
    }

    #[must_use]
    fn crosses_private(access: &ResourceAccess, grant: &Grant) -> bool {
        for resource in iter::once(access.resource()).chain(access.ancestors()) {
            if resource.resource_id() == grant.resource_id() {
                return false;
            }
            if resource.visibility() == Visibility::Private {
                return true;
            }
        }
        false
    }

    fn decision(
        access: &ResourceAccess,
        allowed: bool,
        reason: Reason,
        matched: Vec<NumericID>,
        denied_by: Option<NumericID>,
    ) -> Decision {
        let resource = access.resource();
        let mut auth_path = Vec::with_capacity(access.ancestors().len().saturating_add(1));
        auth_path.push(ResourceRef::new(resource.kind(), resource.entity_id()));
        auth_path.extend(
            access
                .ancestors()
                .iter()
                .map(|ancestor| ResourceRef::new(ancestor.kind(), ancestor.entity_id())),
        );
        Decision {
            explanation: Explanation {
                allowed,
                auth_path,
                denied_by,
                matched,
                reason,
                visibility: resource.visibility(),
            },
        }
    }

    fn evaluate(
        caller: &User,
        access: &ResourceAccess,
        action: Action,
        child_kind: Option<ChildKind>,
        lend_relations: bool,
    ) -> Decision {
        let resource = access.resource();

        // important: An upload is decided owner-only before every other rule, including
        // the root's bypass. No grant widens it.
        if resource.kind() == ResourceKind::Upload {
            return Self::decision(
                access,
                resource.owner_id() == Some(caller.id()),
                Reason::Upload,
                Vec::new(),
                None,
            );
        }

        if caller.is_root_admin() {
            return Self::decision(access, true, Reason::Root, Vec::new(), None);
        }

        if resource.kind().is_asset() {
            return Self::evaluate_asset(caller, access, action, child_kind);
        }

        if resource.kind() == ResourceKind::User
            && resource.entity_id() == caller.id()
            && action.is_read()
        {
            return Self::decision(access, true, Reason::OwnAccount, Vec::new(), None);
        }

        let matching: Vec<&Grant> = access
            .grants()
            .iter()
            .filter(|grant| Self::on_chain(access, grant))
            .filter(|grant| grant.applies_to(caller.id(), caller.role()))
            .filter(|grant| grant.matches(action, child_kind))
            .filter(|grant| !grant.is_role() || !Self::crosses_private(access, grant))
            .collect();
        let matched: Vec<NumericID> = matching.iter().map(|grant| grant.id()).collect();

        if let Some(deny) = matching
            .iter()
            .find(|grant| grant.effect() == GrantEffect::Deny)
        {
            return Self::decision(access, false, Reason::Deny, matched, Some(deny.id()));
        }

        if Self::owner_allows(caller, access, action) {
            return Self::decision(access, true, Reason::Owner, matched, None);
        }

        if matching
            .iter()
            .any(|grant| grant.effect() == GrantEffect::Allow)
        {
            return Self::decision(access, true, Reason::Grant, matched, None);
        }

        if !Self::has_private_ancestor(access)
            && Self::visibility_allows(resource.visibility(), action)
        {
            return Self::decision(access, true, Reason::Visibility, matched, None);
        }

        if lend_relations
            && Self::is_lent_action(action)
            && access.relations().iter().any(|relation| {
                if !relation.kind().is_containment() {
                    return false;
                }
                let container = ResourceAccess::new(
                    relation.container().clone(),
                    relation.ancestors().to_vec(),
                    relation.grants().to_vec(),
                    Vec::new(),
                );
                Self::evaluate(caller, &container, Action::View, None, false).is_allowed()
            })
        {
            return Self::decision(access, true, Reason::Relation, matched, None);
        }

        Self::decision(access, false, Reason::Default, matched, None)
    }

    fn evaluate_asset(
        caller: &User,
        access: &ResourceAccess,
        action: Action,
        child_kind: Option<ChildKind>,
    ) -> Decision {
        let resource = access.resource();

        if resource
            .owner_id()
            .is_some_and(|owner_id| owner_id == caller.id())
        {
            return Self::decision(access, true, Reason::Owner, Vec::new(), None);
        }

        let Some((holder, ancestors)) = access.ancestors().split_first() else {
            return Self::decision(access, false, Reason::Default, Vec::new(), None);
        };
        let holder_access = ResourceAccess::new(
            holder.clone(),
            ancestors.to_vec(),
            access.grants().to_vec(),
            Vec::new(),
        );
        let holder_decision = Self::evaluate(caller, &holder_access, action, child_kind, true);
        let explanation = holder_decision.explanation();
        Self::decision(
            access,
            explanation.allowed,
            explanation.reason,
            explanation.matched.clone(),
            explanation.denied_by,
        )
    }

    #[must_use]
    fn has_private_ancestor(access: &ResourceAccess) -> bool {
        access
            .ancestors()
            .iter()
            .any(|ancestor| ancestor.visibility() == Visibility::Private)
    }

    #[must_use]
    fn is_lent_action(action: Action) -> bool {
        matches!(
            action,
            Action::Discover | Action::ViewMetadata | Action::View | Action::Stream
        )
    }

    #[must_use]
    fn on_chain(access: &ResourceAccess, grant: &Grant) -> bool {
        grant.resource_id() == access.resource().resource_id()
            || access
                .ancestors()
                .iter()
                .any(|ancestor| ancestor.resource_id() == grant.resource_id())
    }

    #[must_use]
    fn owner_allows(caller: &User, access: &ResourceAccess, action: Action) -> bool {
        access
            .resource()
            .owner_id()
            .or_else(|| access.ancestors().iter().find_map(Resource::owner_id))
            .is_some_and(|owner_id| owner_id == caller.id() && ResourceRole::Owner.includes(action))
    }

    #[must_use]
    fn visibility_allows(visibility: Visibility, action: Action) -> bool {
        match visibility {
            Visibility::Private => false,
            Visibility::Restricted => matches!(action, Action::Discover | Action::ViewMetadata),
            Visibility::Public => ResourceRole::Viewer.includes(action),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;
    use std::error::Error;

    use crate::domain::NumericID;
    use crate::domain::model::{
        ChildKind, Grant, GrantEffect, Principal, RelationSource, Resource, ResourceAccess,
        ResourceKind, ResourceRelationKind, ResourceRole, Role, User, Visibility,
    };

    fn user(id: NumericID, role: Role) -> Result<User, Box<dyn Error>> {
        Ok(User::try_new(
            id,
            "caller".to_owned(),
            None,
            id.max(1),
            role,
        )?)
    }

    fn resource(
        id: NumericID,
        kind: ResourceKind,
        owner: Option<NumericID>,
        visibility: Visibility,
    ) -> Resource {
        Resource::from_stored(id, kind, id, owner, None, visibility)
    }

    fn held_resource(
        id: NumericID,
        kind: ResourceKind,
        owner: Option<NumericID>,
        auth_parent_id: NumericID,
        visibility: Visibility,
    ) -> Resource {
        Resource::from_stored(id, kind, id, owner, Some(auth_parent_id), visibility)
    }

    fn access(
        resource: Resource,
        grants: Vec<Grant>,
        relations: Vec<RelationSource>,
    ) -> ResourceAccess {
        ResourceAccess::new(resource, Vec::new(), grants, relations)
    }

    fn grant(
        principal: Principal,
        resource_id: NumericID,
        role: ResourceRole,
        effect: GrantEffect,
    ) -> Grant {
        Grant::from_stored(0, principal, resource_id, role, ChildKind::All, effect)
    }

    // proves: SCN-AUTHORIZATION-011-C — Business rule
    #[test]
    fn owner_allows_manage_permissions() -> Result<(), Box<dyn Error>> {
        // Arrange
        let caller = user(3, Role::Standard)?;
        let access = access(
            resource(10, ResourceKind::Gallery, Some(3), Visibility::Private),
            Vec::new(),
            Vec::new(),
        );

        // Act
        let decision = Authorization::authorize(&caller, &access, Action::ManagePermissions, None);

        // Assert
        assert!(decision.is_allowed());
        Ok(())
    }

    #[test]
    fn an_owner_reaches_a_child_by_inheritance() -> Result<(), Box<dyn Error>> {
        // Arrange
        let caller = user(3, Role::Standard)?;
        let parent = resource(10, ResourceKind::Gallery, Some(3), Visibility::Private);
        let child = resource(11, ResourceKind::GalleryItem, None, Visibility::Private);
        let access = ResourceAccess::new(child, vec![parent], Vec::new(), Vec::new());

        // Act
        let decision = Authorization::authorize(&caller, &access, Action::EditMetadata, None);

        // Assert
        assert!(decision.is_allowed());
        Ok(())
    }

    // proves: SCN-AUTHORIZATION-035-C — Security
    #[test]
    fn a_role_grant_stops_at_a_private_resource() -> Result<(), Box<dyn Error>> {
        // Arrange: a public recording under a private album, with the role grant on the catalogue.
        let caller = user(3, Role::Standard)?;
        let recording = resource(11, ResourceKind::MusicRecording, None, Visibility::Public);
        let album = held_resource(10, ResourceKind::MusicAlbum, None, 1, Visibility::Private);
        let catalogue = resource(1, ResourceKind::Catalogue, None, Visibility::Public);
        let access = ResourceAccess::new(
            recording,
            vec![album, catalogue],
            vec![grant(
                Principal::Role(Role::Standard),
                1,
                ResourceRole::Viewer,
                GrantEffect::Allow,
            )],
            Vec::new(),
        );

        // Act
        let decision = Authorization::authorize(&caller, &access, Action::ViewMetadata, None);

        // Assert
        assert!(!decision.is_allowed());
        Ok(())
    }

    #[test]
    fn a_user_grant_crosses_a_private_resource() -> Result<(), Box<dyn Error>> {
        // Arrange: the same tree, shared by a user grant on the private album.
        let caller = user(3, Role::Standard)?;
        let recording = resource(11, ResourceKind::MusicRecording, None, Visibility::Public);
        let album = held_resource(10, ResourceKind::MusicAlbum, None, 1, Visibility::Private);
        let catalogue = resource(1, ResourceKind::Catalogue, None, Visibility::Public);
        let access = ResourceAccess::new(
            recording,
            vec![album, catalogue],
            vec![grant(
                Principal::User(3),
                10,
                ResourceRole::Viewer,
                GrantEffect::Allow,
            )],
            Vec::new(),
        );

        // Act
        let decision = Authorization::authorize(&caller, &access, Action::ViewMetadata, None);

        // Assert
        assert!(decision.is_allowed());
        Ok(())
    }

    #[test]
    fn a_role_grant_on_the_private_resource_itself_applies() -> Result<(), Box<dyn Error>> {
        // Arrange: the grant names the private resource, so it is its own boundary.
        let caller = user(3, Role::Standard)?;
        let album = resource(10, ResourceKind::MusicAlbum, None, Visibility::Private);
        let access = access(
            album,
            vec![grant(
                Principal::Role(Role::Standard),
                10,
                ResourceRole::Viewer,
                GrantEffect::Allow,
            )],
            Vec::new(),
        );

        // Act
        let decision = Authorization::authorize(&caller, &access, Action::ViewMetadata, None);

        // Assert
        assert!(decision.is_allowed());
        Ok(())
    }

    #[test]
    fn a_deny_defeats_a_peer_allow() -> Result<(), Box<dyn Error>> {
        // Arrange
        let caller = user(3, Role::Standard)?;
        let grants = vec![
            grant(
                Principal::User(3),
                10,
                ResourceRole::Viewer,
                GrantEffect::Allow,
            ),
            grant(
                Principal::User(3),
                10,
                ResourceRole::Viewer,
                GrantEffect::Deny,
            ),
        ];
        let access = access(
            resource(10, ResourceKind::Gallery, Some(9), Visibility::Private),
            grants,
            Vec::new(),
        );

        // Act
        let decision = Authorization::authorize(&caller, &access, Action::View, None);

        // Assert
        assert!(!decision.is_allowed());
        Ok(())
    }

    #[test]
    fn an_ancestor_deny_defeats_a_child_allow() -> Result<(), Box<dyn Error>> {
        // Arrange
        let caller = user(3, Role::Standard)?;
        let parent = resource(10, ResourceKind::Gallery, Some(9), Visibility::Private);
        let child = resource(11, ResourceKind::GalleryItem, None, Visibility::Private);
        let grants = vec![
            grant(
                Principal::User(3),
                10,
                ResourceRole::Viewer,
                GrantEffect::Deny,
            ),
            grant(
                Principal::User(3),
                11,
                ResourceRole::Viewer,
                GrantEffect::Allow,
            ),
        ];
        let access = ResourceAccess::new(child, vec![parent], grants, Vec::new());

        // Act
        let decision = Authorization::authorize(&caller, &access, Action::View, None);

        // Assert
        assert!(!decision.is_allowed());
        Ok(())
    }

    #[test]
    fn a_child_deny_defeats_an_inherited_allow() -> Result<(), Box<dyn Error>> {
        // Arrange
        let caller = user(3, Role::Standard)?;
        let parent = resource(10, ResourceKind::Gallery, Some(9), Visibility::Private);
        let child = resource(11, ResourceKind::GalleryItem, None, Visibility::Private);
        let grants = vec![
            grant(
                Principal::User(3),
                10,
                ResourceRole::Viewer,
                GrantEffect::Allow,
            ),
            grant(
                Principal::User(3),
                11,
                ResourceRole::Viewer,
                GrantEffect::Deny,
            ),
        ];
        let access = ResourceAccess::new(child, vec![parent], grants, Vec::new());

        // Act
        let decision = Authorization::authorize(&caller, &access, Action::View, None);

        // Assert
        assert!(!decision.is_allowed());
        Ok(())
    }

    // proves: SCN-AUTHORIZATION-005-B, SCN-AUTHORIZATION-013-A — Business rule
    #[test]
    fn a_role_grant_applies_to_the_role() -> Result<(), Box<dyn Error>> {
        // Arrange
        let standard = user(3, Role::Standard)?;
        let admin = user(4, Role::Admin)?;
        let grants = vec![grant(
            Principal::Role(Role::Admin),
            10,
            ResourceRole::Viewer,
            GrantEffect::Allow,
        )];
        let access = access(
            resource(10, ResourceKind::Gallery, Some(9), Visibility::Private),
            grants,
            Vec::new(),
        );

        // Act
        let standard_decision = Authorization::authorize(&standard, &access, Action::View, None);
        let admin_decision = Authorization::authorize(&admin, &access, Action::View, None);

        // Assert
        assert!(!standard_decision.is_allowed());
        assert!(admin_decision.is_allowed());
        Ok(())
    }

    // proves: SCN-AUTHORIZATION-016-A, SCN-AUTHORIZATION-016-B — Security
    #[test]
    fn a_private_resource_conceals_and_a_restricted_one_exposes_metadata()
    -> Result<(), Box<dyn Error>> {
        // Arrange
        let caller = user(3, Role::Standard)?;
        let private = access(
            resource(10, ResourceKind::Gallery, Some(9), Visibility::Private),
            Vec::new(),
            Vec::new(),
        );
        let restricted = access(
            resource(11, ResourceKind::Gallery, Some(9), Visibility::Restricted),
            Vec::new(),
            Vec::new(),
        );

        // Act
        let private_decision = Authorization::authorize(&caller, &private, Action::View, None);
        let metadata = Authorization::authorize(&caller, &restricted, Action::ViewMetadata, None);
        let view = Authorization::authorize(&caller, &restricted, Action::View, None);

        // Assert
        assert!(!private_decision.is_allowed());
        assert!(metadata.is_allowed());
        assert!(!view.is_allowed());
        Ok(())
    }

    // proves: SCN-AUTHORIZATION-016-C, SCN-AUTHORIZATION-016-D, SCN-AUTHORIZATION-007-B — Security
    #[test]
    fn public_grants_the_viewer_actions_but_not_download() -> Result<(), Box<dyn Error>> {
        // Arrange
        let caller = user(3, Role::Standard)?;
        let access = access(
            resource(10, ResourceKind::MusicPlaylist, Some(9), Visibility::Public),
            Vec::new(),
            Vec::new(),
        );

        // Act
        let view = Authorization::authorize(&caller, &access, Action::View, None);
        let stream = Authorization::authorize(&caller, &access, Action::Stream, None);
        let download = Authorization::authorize(&caller, &access, Action::Download, None);

        // Assert
        assert!(view.is_allowed());
        assert!(stream.is_allowed());
        assert!(!download.is_allowed());
        Ok(())
    }

    // proves: SCN-AUTHORIZATION-017-B, SCN-AUTHORIZATION-015-B — Business rule
    #[test]
    fn the_root_bypasses_every_deny_but_not_an_upload() -> Result<(), Box<dyn Error>> {
        // Arrange
        let root = user(0, Role::Admin)?;
        let grants = vec![grant(
            Principal::User(0),
            10,
            ResourceRole::Viewer,
            GrantEffect::Deny,
        )];
        let gallery = access(
            resource(10, ResourceKind::Gallery, Some(9), Visibility::Private),
            grants,
            Vec::new(),
        );
        let upload = access(
            resource(11, ResourceKind::Upload, Some(9), Visibility::Private),
            Vec::new(),
            Vec::new(),
        );

        // Act
        let gallery_decision = Authorization::authorize(&root, &gallery, Action::Delete, None);
        let upload_decision = Authorization::authorize(&root, &upload, Action::View, None);

        // Assert
        assert!(gallery_decision.is_allowed());
        assert!(!upload_decision.is_allowed());
        Ok(())
    }

    // proves: SCN-UPLOAD-018-A — Security
    #[test]
    fn an_upload_is_owner_only() -> Result<(), Box<dyn Error>> {
        // Arrange
        let owner = user(3, Role::Standard)?;
        let other = user(4, Role::Standard)?;
        let access = access(
            resource(10, ResourceKind::Upload, Some(3), Visibility::Private),
            Vec::new(),
            Vec::new(),
        );

        // Act
        let owner_decision = Authorization::authorize(&owner, &access, Action::ReplaceMedia, None);
        let other_decision = Authorization::authorize(&other, &access, Action::View, None);

        // Assert
        assert!(owner_decision.is_allowed());
        assert!(!other_decision.is_allowed());
        Ok(())
    }

    // proves: SCN-USER-023-A — Positive
    #[test]
    fn a_caller_reads_its_own_account_without_a_grant() -> Result<(), Box<dyn Error>> {
        // Arrange
        let caller = user(3, Role::Standard)?;
        let own = access(
            resource(3, ResourceKind::User, None, Visibility::Private),
            Vec::new(),
            Vec::new(),
        );
        let other = access(
            resource(4, ResourceKind::User, None, Visibility::Private),
            Vec::new(),
            Vec::new(),
        );

        // Act
        let own_decision = Authorization::authorize(&caller, &own, Action::ViewMetadata, None);
        let other_decision = Authorization::authorize(&caller, &other, Action::ViewMetadata, None);

        // Assert
        assert!(own_decision.is_allowed());
        assert!(!other_decision.is_allowed());
        Ok(())
    }

    // proves: SCN-AUTHORIZATION-003-A, SCN-AUTHORIZATION-003-B — Business rule
    #[test]
    fn an_album_membership_lends_listening_but_no_download_or_edit() -> Result<(), Box<dyn Error>> {
        // Arrange
        let caller = user(3, Role::Standard)?;
        let album = resource(10, ResourceKind::MusicAlbum, Some(9), Visibility::Public);
        let relation = RelationSource::new(
            ResourceRelationKind::AlbumMember,
            album,
            Vec::new(),
            Vec::new(),
        );
        let recording = access(
            resource(11, ResourceKind::MusicRecording, None, Visibility::Private),
            Vec::new(),
            vec![relation],
        );

        // Act
        let discover = Authorization::authorize(&caller, &recording, Action::Discover, None);
        let metadata = Authorization::authorize(&caller, &recording, Action::ViewMetadata, None);
        let stream = Authorization::authorize(&caller, &recording, Action::Stream, None);
        let download = Authorization::authorize(&caller, &recording, Action::Download, None);
        let edit = Authorization::authorize(&caller, &recording, Action::EditMetadata, None);

        // Assert
        assert!(discover.is_allowed());
        assert!(metadata.is_allowed());
        assert!(stream.is_allowed());
        assert!(!download.is_allowed());
        assert!(!edit.is_allowed());
        Ok(())
    }

    // proves: SCN-AUTHORIZATION-003-C — Business rule
    #[test]
    fn a_deny_on_the_target_defeats_a_relation_lend() -> Result<(), Box<dyn Error>> {
        // Arrange
        let caller = user(3, Role::Standard)?;
        let album = resource(10, ResourceKind::MusicAlbum, Some(9), Visibility::Public);
        let grants = vec![grant(
            Principal::User(3),
            11,
            ResourceRole::Viewer,
            GrantEffect::Deny,
        )];
        let recording = access(
            resource(11, ResourceKind::MusicRecording, None, Visibility::Private),
            grants,
            vec![RelationSource::new(
                ResourceRelationKind::AlbumMember,
                album,
                Vec::new(),
                Vec::new(),
            )],
        );

        // Act
        let stream = Authorization::authorize(&caller, &recording, Action::Stream, None);

        // Assert
        assert!(!stream.is_allowed());
        Ok(())
    }

    // proves: SCN-AUTHORIZATION-003-D, SCN-AUTHORIZATION-003-E — Security
    #[test]
    fn a_reference_or_credit_edge_lends_nothing() -> Result<(), Box<dyn Error>> {
        // Arrange
        let caller = user(3, Role::Standard)?;
        let playlist = resource(10, ResourceKind::MusicPlaylist, Some(9), Visibility::Public);
        let group = resource(12, ResourceKind::MusicGroup, Some(9), Visibility::Public);
        let recording = access(
            resource(11, ResourceKind::MusicRecording, None, Visibility::Private),
            Vec::new(),
            vec![RelationSource::new(
                ResourceRelationKind::PlaylistEntry,
                playlist,
                Vec::new(),
                Vec::new(),
            )],
        );
        let album = access(
            resource(13, ResourceKind::MusicAlbum, None, Visibility::Private),
            Vec::new(),
            vec![RelationSource::new(
                ResourceRelationKind::GroupMember,
                group,
                Vec::new(),
                Vec::new(),
            )],
        );

        // Act
        let metadata = Authorization::authorize(&caller, &recording, Action::ViewMetadata, None);
        let stream = Authorization::authorize(&caller, &recording, Action::Stream, None);
        let view = Authorization::authorize(&caller, &album, Action::View, None);

        // Assert
        assert!(!metadata.is_allowed());
        assert!(!stream.is_allowed());
        assert!(!view.is_allowed());
        Ok(())
    }

    // proves: SCN-AUTHORIZATION-025-A — Business rule
    #[test]
    fn catalogue_artwork_follows_its_resource() -> Result<(), Box<dyn Error>> {
        // Arrange
        let caller = user(3, Role::Standard)?;
        let album = resource(10, ResourceKind::MusicAlbum, Some(9), Visibility::Public);
        let image = held_resource(11, ResourceKind::Image, Some(9), 10, Visibility::Private);
        let file = held_resource(12, ResourceKind::File, Some(9), 11, Visibility::Private);
        let image_access = ResourceAccess::new(image, vec![album.clone()], Vec::new(), Vec::new());
        let file_access = ResourceAccess::new(file, vec![album], Vec::new(), Vec::new());

        // Act
        let artwork = Authorization::authorize(&caller, &image_access, Action::View, None);
        let backing = Authorization::authorize(&caller, &file_access, Action::View, None);

        // Assert
        assert!(artwork.is_allowed());
        assert!(backing.is_allowed());
        Ok(())
    }

    // proves: SCN-AUTHORIZATION-025-B — Business rule
    #[test]
    fn a_gallery_image_follows_its_gallery() -> Result<(), Box<dyn Error>> {
        // Arrange
        let caller = user(3, Role::Standard)?;
        let gallery = resource(10, ResourceKind::Gallery, Some(9), Visibility::Private);
        let item = held_resource(11, ResourceKind::GalleryItem, None, 10, Visibility::Private);
        let image = held_resource(12, ResourceKind::Image, Some(9), 11, Visibility::Private);
        let grants = vec![grant(
            Principal::User(3),
            10,
            ResourceRole::Viewer,
            GrantEffect::Allow,
        )];
        let access = ResourceAccess::new(image, vec![item, gallery], grants, Vec::new());

        // Act
        let view = Authorization::authorize(&caller, &access, Action::View, None);

        // Assert
        assert!(view.is_allowed());
        Ok(())
    }

    // proves: SCN-AUTHORIZATION-025-C — Security
    #[test]
    fn an_orphan_asset_is_owner_only() -> Result<(), Box<dyn Error>> {
        // Arrange
        let caller = user(3, Role::Standard)?;
        let owner = user(4, Role::Standard)?;
        let access = access(
            resource(10, ResourceKind::Image, Some(4), Visibility::Public),
            Vec::new(),
            Vec::new(),
        );

        // Act
        let other = Authorization::authorize(&caller, &access, Action::View, None);
        let own = Authorization::authorize(&owner, &access, Action::View, None);

        // Assert
        assert!(!other.is_allowed());
        assert!(own.is_allowed());
        Ok(())
    }

    // proves: SCN-AUTHORIZATION-025-D — Business rule
    #[test]
    fn a_playlist_cover_follows_its_playlist() -> Result<(), Box<dyn Error>> {
        // Arrange
        let caller = user(3, Role::Standard)?;
        let playlist = resource(10, ResourceKind::MusicPlaylist, Some(9), Visibility::Public);
        let image = held_resource(11, ResourceKind::Image, Some(9), 10, Visibility::Private);
        let access = ResourceAccess::new(image, vec![playlist], Vec::new(), Vec::new());

        // Act
        let view = Authorization::authorize(&caller, &access, Action::View, None);

        // Assert
        assert!(view.is_allowed());
        Ok(())
    }

    // proves: SCN-AUTHORIZATION-025-E — Security
    #[test]
    fn a_deny_on_the_holder_denies_the_asset() -> Result<(), Box<dyn Error>> {
        // Arrange
        let caller = user(3, Role::Standard)?;
        let album = resource(10, ResourceKind::MusicAlbum, Some(9), Visibility::Public);
        let grants = vec![grant(
            Principal::User(3),
            10,
            ResourceRole::Viewer,
            GrantEffect::Deny,
        )];
        let image = held_resource(11, ResourceKind::Image, Some(9), 10, Visibility::Private);
        let access = ResourceAccess::new(image, vec![album], grants, Vec::new());

        // Act
        let view = Authorization::authorize(&caller, &access, Action::View, None);

        // Assert
        assert!(!view.is_allowed());
        Ok(())
    }

    // proves: SCN-AUTHORIZATION-025-F — Security
    #[test]
    fn a_grant_on_the_asset_grants_nothing() -> Result<(), Box<dyn Error>> {
        // Arrange
        let caller = user(3, Role::Standard)?;
        let grants = vec![grant(
            Principal::User(3),
            10,
            ResourceRole::Viewer,
            GrantEffect::Allow,
        )];
        let access = access(
            resource(10, ResourceKind::Image, Some(9), Visibility::Public),
            grants,
            Vec::new(),
        );

        // Act
        let view = Authorization::authorize(&caller, &access, Action::View, None);

        // Assert
        assert!(!view.is_allowed());
        Ok(())
    }

    #[test]
    fn a_holder_decision_keeps_the_path_without_asset_grant_detail() -> Result<(), Box<dyn Error>> {
        // Arrange: an allow that names the asset must not be reported as its cause.
        let caller = user(3, Role::Standard)?;
        let album = resource(10, ResourceKind::MusicAlbum, Some(9), Visibility::Public);
        let grants = vec![grant(
            Principal::User(3),
            11,
            ResourceRole::Viewer,
            GrantEffect::Allow,
        )];
        let image = held_resource(11, ResourceKind::Image, Some(9), 10, Visibility::Private);
        let access = ResourceAccess::new(image, vec![album], grants, Vec::new());

        // Act
        let decision = Authorization::authorize(&caller, &access, Action::View, None);

        // Assert
        assert!(decision.is_allowed());
        assert_eq!(decision.explanation().reason(), Reason::Visibility);
        assert_eq!(
            decision.explanation().auth_path(),
            &[
                ResourceRef::new(ResourceKind::Image, 11),
                ResourceRef::new(ResourceKind::MusicAlbum, 10),
            ]
        );
        assert!(decision.explanation().matched().is_empty());
        assert_eq!(decision.explanation().denied_by(), None);
        Ok(())
    }

    // proves: SCN-AUTHORIZATION-008-A — Negative
    #[test]
    fn a_create_child_grant_names_its_child_kind() -> Result<(), Box<dyn Error>> {
        // Arrange
        let caller = user(3, Role::Standard)?;
        let grants = vec![Grant::from_stored(
            0,
            Principal::User(3),
            10,
            ResourceRole::Contributor,
            ChildKind::Gallery,
            GrantEffect::Allow,
        )];
        let access = access(
            resource(
                10,
                ResourceKind::GalleryCollection,
                None,
                Visibility::Private,
            ),
            grants,
            Vec::new(),
        );

        // Act
        let gallery = Authorization::authorize(
            &caller,
            &access,
            Action::CreateChild,
            Some(ChildKind::Gallery),
        );
        let film = Authorization::authorize(
            &caller,
            &access,
            Action::CreateChild,
            Some(ChildKind::Movie),
        );

        // Assert
        assert!(gallery.is_allowed());
        assert!(!film.is_allowed());
        Ok(())
    }

    // proves: SCN-AUTHORIZATION-006-A — Business rule
    #[test]
    fn every_action_renders_its_stable_stored_name() {
        // Act & Assert
        assert_eq!(Action::Discover.as_wire(), "discover");
        assert_eq!(Action::ViewMetadata.as_wire(), "view_metadata");
        assert_eq!(Action::View.as_wire(), "view");
        assert_eq!(Action::Stream.as_wire(), "stream");
        assert_eq!(Action::Download.as_wire(), "download");
        assert_eq!(Action::CreateChild.as_wire(), "create_child");
        assert_eq!(Action::EditMetadata.as_wire(), "edit_metadata");
        assert_eq!(Action::ReplaceMedia.as_wire(), "replace_media");
        assert_eq!(Action::Share.as_wire(), "share");
        assert_eq!(Action::ManagePermissions.as_wire(), "manage_permissions");
        assert_eq!(Action::Delete.as_wire(), "delete");
        assert_eq!(Action::ChangeRole.as_wire(), "change_role");
        assert_eq!(Action::ReplaceCredential.as_wire(), "replace_credential");
    }

    #[rstest]
    #[case::audio(ResourceKind::Audio)]
    #[case::file(ResourceKind::File)]
    #[case::image(ResourceKind::Image)]
    #[case::video(ResourceKind::Video)]
    fn asset_kinds_are_assets(#[case] kind: ResourceKind) {
        // Act & Assert
        assert!(kind.is_asset());
    }

    #[rstest]
    #[case::album(ResourceKind::MusicAlbum)]
    #[case::gallery(ResourceKind::Gallery)]
    #[case::gallery_item(ResourceKind::GalleryItem)]
    #[case::library(ResourceKind::Library)]
    #[case::playlist(ResourceKind::MusicPlaylist)]
    #[case::recording(ResourceKind::MusicRecording)]
    #[case::upload(ResourceKind::Upload)]
    #[case::user(ResourceKind::User)]
    fn other_kinds_are_not_assets(#[case] kind: ResourceKind) {
        // Act & Assert
        assert!(!kind.is_asset());
    }

    #[rstest]
    #[case::album_member(ResourceRelationKind::AlbumMember, true)]
    #[case::group_member(ResourceRelationKind::GroupMember, false)]
    #[case::playlist_entry(ResourceRelationKind::PlaylistEntry, false)]
    fn containment_is_the_album_member_edge(
        #[case] kind: ResourceRelationKind,
        #[case] expected: bool,
    ) {
        // Act & Assert
        assert_eq!(kind.is_containment(), expected);
    }

    // proves: SCN-AUTHORIZATION-011-A, SCN-AUTHORIZATION-011-B — Security
    #[test]
    fn the_role_bundles_contain_their_documented_actions() {
        // Act & Assert
        assert!(
            ResourceRole::Viewer.includes(Action::Discover)
                && ResourceRole::Viewer.includes(Action::ViewMetadata)
                && ResourceRole::Viewer.includes(Action::View)
                && ResourceRole::Viewer.includes(Action::Stream)
        );
        assert!(ResourceRole::Downloader.includes(Action::Download));
        assert!(ResourceRole::Contributor.includes(Action::CreateChild));
        assert!(
            ResourceRole::Editor.includes(Action::EditMetadata)
                && ResourceRole::Editor.includes(Action::ReplaceMedia)
        );
        assert!(
            ResourceRole::Manager.includes(Action::Share)
                && ResourceRole::Manager.includes(Action::Delete)
        );
        assert!(ResourceRole::Owner.includes(Action::ManagePermissions));
        assert!(!ResourceRole::Manager.includes(Action::ManagePermissions));
    }
}
