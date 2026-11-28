//! The `get_permission_summary` handler: return a user's effective permissions.

use axum::extract::{Query, State};
use axum::response::Response;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

use crate::application::port::{
    GetPermissionSummaryCommand, PermissionDecisionQuery, PermissionSummary,
};
use crate::domain::NumericID;
use crate::domain::model::{ResourceRef, Role};
use crate::domain::service::Explanation;
use crate::infrastructure::inbound::rest::handler::identity::{
    ActionWire, GrantBody, ResourceBody, ResourceKindWire, VisibilityWire, parse_action,
    parse_resource_kind,
};
use crate::infrastructure::inbound::rest::middleware::AuthenticatedUser;
use crate::infrastructure::inbound::rest::{ApiError, AppState, ErrorBody, SelfLinks, hal_json};

#[derive(Debug, Serialize, ToSchema)]
#[schema(description = "Explanation of one authorization decision.")]
#[non_exhaustive]
pub(crate) struct DecisionResponse {
    pub allowed: bool,
    pub auth_path: Vec<ResourceBody>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub denied_by: Option<NumericID>,
    pub matched: Vec<NumericID>,
    pub reason: String,
    #[schema(value_type = VisibilityWire)]
    pub visibility: String,
}

impl DecisionResponse {
    pub(crate) fn from_explanation(explanation: &Explanation) -> Self {
        Self {
            allowed: explanation.allowed(),
            auth_path: explanation
                .auth_path()
                .iter()
                .map(|address| ResourceBody::new(*address))
                .collect(),
            denied_by: explanation.denied_by(),
            matched: explanation.matched().to_vec(),
            reason: explanation.reason().as_wire().to_owned(),
            visibility: explanation.visibility().as_wire().to_owned(),
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(description = "Effective permissions of one user.")]
#[non_exhaustive]
pub(crate) struct PermissionSummaryResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decision: Option<DecisionResponse>,
    pub grants: Vec<GrantBody>,
    #[serde(rename = "_links")]
    pub links: SelfLinks,
    #[schema(value_type = Role)]
    pub role: String,
    pub user_id: NumericID,
}

impl PermissionSummaryResponse {
    pub(crate) fn from_summary(summary: &PermissionSummary, href: &str) -> Self {
        let grants = summary
            .grants
            .iter()
            .map(|granted| {
                if summary.detailed {
                    GrantBody::detailed(granted)
                } else {
                    GrantBody::effective(granted)
                }
            })
            .collect();
        Self {
            decision: summary
                .explanation
                .as_ref()
                .map(DecisionResponse::from_explanation),
            grants,
            links: SelfLinks::new(href),
            role: summary.role.as_wire().to_owned(),
            user_id: summary.user_id,
        }
    }
}

#[derive(Debug, Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
#[non_exhaustive]
pub(crate) struct PermissionQuery {
    #[param(inline, value_type = Option<ActionWire>)]
    pub action: Option<String>,
    pub resource_id: Option<NumericID>,
    #[param(inline, value_type = Option<ResourceKindWire>)]
    pub resource_kind: Option<String>,
    pub user_id: Option<NumericID>,
}

impl PermissionQuery {
    fn into_command(self, caller_id: NumericID) -> Result<GetPermissionSummaryCommand, ApiError> {
        let user_id = self.user_id.unwrap_or(caller_id);
        let decision = match (self.resource_kind, self.resource_id, self.action) {
            (None, None, None) => None,
            (Some(kind), Some(id), Some(action)) => Some(PermissionDecisionQuery {
                action: parse_action(&action)?,
                resource: ResourceRef::new(parse_resource_kind(&kind)?, id),
            }),
            _ => {
                return Err(ApiError::BadRequest(
                    "resource_kind, resource_id and action must be supplied together".to_owned(),
                ));
            }
        };
        Ok(GetPermissionSummaryCommand {
            caller_id,
            decision,
            user_id,
        })
    }
}

#[utoipa::path(
    get,
    operation_id = "get_permission_summary",
    path = "/permission",
    tag = "identity",
    params(PermissionQuery),
    responses(
        (status = OK, body = PermissionSummaryResponse, content_type = "application/hal+json", description = "Summary returned"),
        (
            status = BAD_REQUEST,
            body = ErrorBody,
            content_type = "application/hal+json",
            description = "Missing or inconsistent query"
        ),
        (
            status = UNAUTHORIZED,
            body = ErrorBody,
            content_type = "application/hal+json",
            description = "Missing or invalid credentials"
        ),
        (
            status = FORBIDDEN,
            body = ErrorBody,
            content_type = "application/hal+json",
            description = "Caller may not read the summary"
        ),
        (
            status = NOT_FOUND,
            body = ErrorBody,
            content_type = "application/hal+json",
            description = "Unknown user or resource"
        ),
        (
            status = UNPROCESSABLE_ENTITY,
            body = ErrorBody,
            content_type = "application/hal+json",
            description = "Unknown action or resource kind"
        ),
        (
            status = INTERNAL_SERVER_ERROR,
            body = ErrorBody,
            content_type = "application/hal+json",
            description = "Unexpected error"
        ),
    ),
    security(
        ("bearer_auth" = [])
    ),
    description = "A caller reads its own summary; another user's summary needs\n`ManagePermissions` on that `User` resource. Supplying `resource_kind`,\n`resource_id` and `action` also returns the explanation, which only a\n`ManagePermissions` holder receives.",
    summary = "Return a user's effective permissions"
)]
pub(crate) async fn get_permission(
    State(state): State<AppState>,
    caller: AuthenticatedUser,
    Query(query): Query<PermissionQuery>,
) -> Result<Response, ApiError> {
    let command = query.into_command(caller.user_id())?;
    let summary = state
        .identity_use_case_factory()
        .get_permission_summary()
        .execute(command)
        .await?;
    let href = format!("/api/v1/identity/permission?user_id={}", summary.user_id);
    Ok(hal_json(PermissionSummaryResponse::from_summary(
        &summary, &href,
    )))
}
