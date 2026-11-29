//! The `identity` handler module: its routes and the representations shared by its handlers.

mod delete_permission_share;
mod get_permission;
mod get_resource_permission;
mod patch_credential;
mod post_login;
mod post_permission_share;
mod post_register;
mod post_setup;
mod post_token;
mod put_resource_permission;

use axum::middleware;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::application::port::{
    GrantRequest, GrantedResource, PermissionError, ResourcePermission,
};
use crate::domain::NumericID;
use crate::domain::model::{
    Action, ChildKind, Grant, GrantEffect, Principal, ResourceKind, ResourceRef, ResourceRole,
    Role, Visibility,
};
use crate::infrastructure::inbound::rest::middleware::{LoginRateLimiter, authenticate};
use crate::infrastructure::inbound::rest::{ApiError, AppState, SelfLinks};
use crate::infrastructure::outbound::jwt::JwtTokenProvider;

#[derive(Debug, Clone, Copy, Deserialize, Serialize, ToSchema)]
#[schema(description = "Wire vocabulary of a resource visibility (`REQ-API-018`).")]
#[serde(rename_all = "UPPERCASE")]
#[non_exhaustive]
pub(crate) enum VisibilityWire {
    Private,
    Public,
    Restricted,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, ToSchema)]
#[schema(
    description = "Wire vocabulary of the actions a permission decision names (`REQ-API-018`)."
)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub(crate) enum ActionWire {
    ChangeRole,
    CreateChild,
    Delete,
    Discover,
    Download,
    EditMetadata,
    ManagePermissions,
    ReplaceCredential,
    ReplaceMedia,
    Share,
    Stream,
    View,
    ViewMetadata,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, ToSchema)]
#[schema(description = "Wire vocabulary of a resource kind (`REQ-API-018`).")]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub(crate) enum ResourceKindWire {
    Audio,
    Catalogue,
    Episode,
    File,
    Gallery,
    GalleryCollection,
    GalleryItem,
    Image,
    Instance,
    Library,
    Movie,
    MusicAlbum,
    MusicGroup,
    MusicMedium,
    MusicPlaylist,
    MusicRecording,
    PlaylistCollection,
    Season,
    Series,
    Upload,
    UploadCollection,
    User,
    UserCollection,
    Video,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, ToSchema)]
#[schema(
    description = "Wire vocabulary of the child kind a grant permits (`REQ-API-018`).\n\n`ADMIN` is absent because it is root-only and is never stored as a grant."
)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub(crate) enum ChildKindWire {
    All,
    Audio,
    Episode,
    File,
    Gallery,
    GalleryItem,
    Image,
    Movie,
    MusicAlbum,
    MusicGroup,
    MusicMedium,
    MusicPlaylist,
    MusicRecording,
    Season,
    Series,
    Upload,
    User,
    Video,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, ToSchema)]
#[schema(description = "Wire vocabulary of a grant effect (`REQ-API-018`).")]
#[serde(rename_all = "UPPERCASE")]
#[non_exhaustive]
pub(crate) enum GrantEffectWire {
    Allow,
    Deny,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, ToSchema)]
#[schema(
    description = "Wire vocabulary of a role a caller may store as a grant (`REQ-API-018`).\n\n`OWNER` is absent because ownership is implicit and is never a user grant."
)]
#[serde(rename_all = "UPPERCASE")]
#[non_exhaustive]
pub(crate) enum GrantRoleWire {
    Contributor,
    Downloader,
    Editor,
    Manager,
    Viewer,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, ToSchema)]
#[schema(description = "Wire vocabulary of a read role a share grants (`REQ-API-018`).")]
#[serde(rename_all = "UPPERCASE")]
#[non_exhaustive]
pub(crate) enum ShareRoleWire {
    Downloader,
    Viewer,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, ToSchema)]
#[schema(
    description = "Wire vocabulary of the effect a share requests (`REQ-API-018`).\n\n`DENY` is absent because a share SHALL NOT grant a Deny."
)]
#[serde(rename_all = "UPPERCASE")]
#[non_exhaustive]
pub(crate) enum ShareEffectWire {
    Allow,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, ToSchema)]
#[schema(
    description = "Wire vocabulary of a resource role a permission representation reports (`REQ-API-018`)."
)]
#[serde(rename_all = "UPPERCASE")]
#[non_exhaustive]
pub(crate) enum ResourceRoleWire {
    Contributor,
    Downloader,
    Editor,
    Manager,
    Owner,
    Viewer,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, ToSchema)]
#[schema(description = "Wire vocabulary of a principal kind a grant may name (`REQ-API-018`).")]
#[serde(rename_all = "UPPERCASE")]
#[non_exhaustive]
pub(crate) enum PrincipalKindWire {
    Role,
    User,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, ToSchema)]
#[schema(
    description = "Wire vocabulary of a principal kind a representation reports (`REQ-API-018`).\n\n`ROOT` is response-only: the root holds no stored grant, so a request never\nnames it."
)]
#[serde(rename_all = "UPPERCASE")]
#[non_exhaustive]
pub(crate) enum PrincipalKindResponseWire {
    Role,
    Root,
    User,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[schema(description = "Kind, identifier and stored identity of one addressed resource.")]
#[non_exhaustive]
pub(crate) struct ResourceBody {
    pub id: NumericID,
    #[schema(value_type = ResourceKindWire)]
    pub kind: String,
}

impl ResourceBody {
    pub(crate) fn new(address: ResourceRef) -> Self {
        Self {
            id: address.id(),
            kind: address.kind().as_wire().to_owned(),
        }
    }
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[schema(description = "The principal a grant names.")]
#[non_exhaustive]
pub(crate) struct PrincipalBody {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<NumericID>,
    #[schema(value_type = PrincipalKindResponseWire)]
    pub kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = Option<Role>)]
    pub role: Option<String>,
}

impl PrincipalBody {
    pub(crate) fn from_principal(principal: Principal) -> Self {
        match principal {
            Principal::Role(role) => Self {
                id: None,
                kind: "ROLE".to_owned(),
                role: Some(role.as_wire().to_owned()),
            },
            Principal::Root => Self {
                id: None,
                kind: "ROOT".to_owned(),
                role: None,
            },
            Principal::User(id) => Self {
                id: Some(id),
                kind: "USER".to_owned(),
                role: None,
            },
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(description = "Visibility, owner and grants of one resource.")]
#[non_exhaustive]
pub(crate) struct ResourcePermissionBody {
    pub address: ResourceBody,
    pub grants: Vec<GrantBody>,
    #[serde(rename = "_links")]
    pub links: SelfLinks,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner_id: Option<NumericID>,
    #[schema(value_type = VisibilityWire)]
    pub visibility: String,
}

impl ResourcePermissionBody {
    pub(crate) fn from_permission(permission: &ResourcePermission) -> Self {
        Self {
            grants: permission
                .grants
                .iter()
                .map(|grant| GrantBody::from_grant(grant, permission.address))
                .collect(),
            links: SelfLinks::new(&resource_permission_href(permission.address)),
            owner_id: permission.owner_id,
            address: ResourceBody::new(permission.address),
            visibility: permission.visibility.as_wire().to_owned(),
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(description = "One grant as a permission representation reports it.")]
#[non_exhaustive]
pub(crate) struct GrantBody {
    pub address: ResourceBody,
    #[schema(value_type = ChildKindWire)]
    pub child_kind: String,
    #[schema(value_type = GrantEffectWire)]
    pub effect: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub grant_id: Option<NumericID>,
    #[serde(rename = "_links")]
    pub links: SelfLinks,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub principal: Option<PrincipalBody>,
    #[schema(value_type = ResourceRoleWire)]
    pub role: String,
}

impl GrantBody {
    pub(crate) fn detailed(granted: &GrantedResource) -> Self {
        let mut response = Self::effective(granted);
        response.grant_id = Some(granted.grant.id());
        response.principal = Some(PrincipalBody::from_principal(granted.grant.principal()));
        response.links = SelfLinks::new(&share_href(granted.resource, granted.grant.id()));
        response
    }

    pub(crate) fn effective(granted: &GrantedResource) -> Self {
        Self {
            child_kind: granted.grant.child_kind().as_wire().to_owned(),
            effect: granted.grant.effect().as_wire().to_owned(),
            grant_id: None,
            principal: None,
            address: ResourceBody::new(granted.resource),
            links: SelfLinks::new(&resource_permission_href(granted.resource)),
            role: granted.grant.role().as_wire().to_owned(),
        }
    }

    pub(crate) fn from_grant(grant: &Grant, address: ResourceRef) -> Self {
        Self {
            child_kind: grant.child_kind().as_wire().to_owned(),
            effect: grant.effect().as_wire().to_owned(),
            grant_id: Some(grant.id()),
            principal: Some(PrincipalBody::from_principal(grant.principal())),
            address: ResourceBody::new(address),
            links: SelfLinks::new(&share_href(address, grant.id())),
            role: grant.role().as_wire().to_owned(),
        }
    }
}

#[derive(Debug, Deserialize, ToSchema)]
#[schema(description = "The principal a grant names.")]
#[non_exhaustive]
pub(crate) struct PrincipalPayload {
    pub id: Option<NumericID>,
    #[schema(value_type = PrincipalKindWire)]
    pub kind: String,
    #[schema(value_type = Option<Role>)]
    pub role: Option<String>,
}

impl PrincipalPayload {
    pub(crate) fn into_principal(self) -> Result<Principal, ApiError> {
        let Self { id, kind, role } = self;
        let validated_role = match role.as_deref() {
            None => None,
            Some(stored) => {
                Some(Role::from_wire(stored).ok_or_else(|| ApiError::reject_enum("role"))?)
            }
        };
        match kind.as_str() {
            "USER" => {
                let user_id = id.ok_or_else(|| {
                    ApiError::UnprocessableEntity("the principal identifier is required".to_owned())
                })?;
                Ok(Principal::User(user_id))
            }
            "ROLE" => {
                let principal_role = validated_role.ok_or_else(|| {
                    ApiError::UnprocessableEntity("the principal role is required".to_owned())
                })?;
                Ok(Principal::Role(principal_role))
            }
            _ => Err(ApiError::reject_enum("kind")),
        }
    }
}

#[derive(Debug, Deserialize, ToSchema)]
#[schema(description = "One grant a replacement requests.")]
#[non_exhaustive]
pub(crate) struct GrantPayload {
    #[schema(value_type = Option<ChildKindWire>)]
    pub child_kind: Option<String>,
    #[schema(value_type = GrantEffectWire)]
    pub effect: String,
    pub principal: PrincipalPayload,
    #[schema(value_type = GrantRoleWire)]
    pub role: String,
}

impl GrantPayload {
    pub(crate) fn into_request(self) -> Result<GrantRequest, ApiError> {
        let principal = self.principal.into_principal()?;
        let child_kind = match self.child_kind.as_deref() {
            None => ChildKind::All,
            Some(value) => parse_child_kind(value)?,
        };
        Ok(GrantRequest {
            child_kind,
            effect: parse_grant_effect(&self.effect)?,
            principal,
            role: parse_grant_role(&self.role)?,
        })
    }
}

impl From<PermissionError> for ApiError {
    fn from(error: PermissionError) -> Self {
        match error {
            PermissionError::Forbidden => Self::Forbidden(error.to_string()),
            PermissionError::Invalid(reason) => Self::UnprocessableEntity(reason.to_owned()),
            PermissionError::NotFound => Self::NotFound(error.to_string()),
            PermissionError::Unknown(_) => Self::InternalServerError,
        }
    }
}

#[must_use]
pub(crate) fn share_href(address: ResourceRef, grant_id: NumericID) -> String {
    format!(
        "/api/v1/identity/permission/resource/{}/{}/share/{grant_id}",
        address.kind().as_wire(),
        address.id()
    )
}

#[must_use]
pub(crate) fn resource_permission_href(address: ResourceRef) -> String {
    format!(
        "/api/v1/identity/permission/resource/{}/{}",
        address.kind().as_wire(),
        address.id()
    )
}

pub(crate) fn parse_address(kind: &str, id: &str) -> Result<ResourceRef, ApiError> {
    let parsed = id
        .parse::<NumericID>()
        .map_err(|_| ApiError::BadRequest("invalid resource identifier".to_owned()))?;
    Ok(ResourceRef::new(parse_resource_kind(kind)?, parsed))
}

pub(crate) fn parse_action(value: &str) -> Result<Action, ApiError> {
    Action::from_wire(value).ok_or_else(|| ApiError::reject_enum("action"))
}

pub(crate) fn parse_resource_kind(value: &str) -> Result<ResourceKind, ApiError> {
    ResourceKind::from_wire(value).ok_or_else(|| ApiError::reject_enum("resource_kind"))
}

pub(crate) fn parse_grant_role(value: &str) -> Result<ResourceRole, ApiError> {
    ResourceRole::from_wire(value)
        .filter(|role| role.is_grantable_by_user())
        .ok_or_else(|| ApiError::reject_enum("role"))
}

pub(crate) fn parse_share_role(value: &str) -> Result<ResourceRole, ApiError> {
    ResourceRole::from_wire(value)
        .filter(|role| matches!(role, ResourceRole::Viewer | ResourceRole::Downloader))
        .ok_or_else(|| ApiError::reject_enum("role"))
}

pub(crate) fn parse_share_effect(value: Option<&str>) -> Result<(), ApiError> {
    match value {
        None => Ok(()),
        Some(effect) => GrantEffect::from_wire(effect)
            .filter(|stored| *stored == GrantEffect::Allow)
            .map(|_| ())
            .ok_or_else(|| ApiError::reject_enum("effect")),
    }
}

pub(crate) fn parse_child_kind(value: &str) -> Result<ChildKind, ApiError> {
    ChildKind::from_wire(value)
        .filter(|kind| *kind != ChildKind::Admin)
        .ok_or_else(|| ApiError::reject_enum("child_kind"))
}

pub(crate) fn parse_grant_effect(value: &str) -> Result<GrantEffect, ApiError> {
    GrantEffect::from_wire(value).ok_or_else(|| ApiError::reject_enum("effect"))
}

pub(crate) fn parse_visibility(value: &str) -> Result<Visibility, ApiError> {
    Visibility::from_wire(value).ok_or_else(|| ApiError::reject_enum("visibility"))
}

pub(crate) fn identity_protected_router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(get_permission::get_permission))
        .routes(routes!(get_resource_permission::get_resource_permission))
        .routes(routes!(delete_permission_share::delete_permission_share))
        .routes(routes!(patch_credential::patch_credential))
        .routes(routes!(post_permission_share::post_permission_share))
        .routes(routes!(post_register::post_register))
        .routes(routes!(post_token::post_token))
        .routes(routes!(put_resource_permission::put_resource_permission))
}

pub(crate) fn identity_public_router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(post_login::post_login))
        .routes(routes!(post_setup::post_setup))
}

pub(crate) fn identity_routes(state: &AppState, limiter: &LoginRateLimiter) -> OpenApiRouter<()> {
    let protected = identity_protected_router().route_layer(middleware::from_fn_with_state(
        state.clone(),
        authenticate::<JwtTokenProvider>,
    ));

    protected
        .merge(limiter.apply(identity_public_router()))
        .with_state(state.clone())
}
