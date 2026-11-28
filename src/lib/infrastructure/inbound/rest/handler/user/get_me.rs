//! The `get_me` handler: fetch the current user.

use axum::extract::{Query, State};
use axum::response::Response;
use serde::Serialize;
use utoipa::ToSchema;

use crate::application::port::{
    GetCurrentUserCommand, GetCurrentUserError, GetCurrentUserResponse,
};
use crate::domain::NumericID;
use crate::domain::model::Role;
use crate::infrastructure::inbound::rest::handler::NoParametersQuery;
use crate::infrastructure::inbound::rest::handler::user::user_self_href;
use crate::infrastructure::inbound::rest::middleware::AuthenticatedUser;
use crate::infrastructure::inbound::rest::{ApiError, AppState, ErrorBody, SelfLinks, hal_json};

#[derive(Debug, Serialize, ToSchema)]
#[schema(description = "Current user returned by a successful lookup.")]
#[non_exhaustive]
struct GetMeResponse {
    #[schema(format = "email")]
    pub email: Option<String>,
    pub id: NumericID,
    #[serde(rename = "_links")]
    pub links: SelfLinks,
    pub role: Role,
    pub username: String,
}

impl From<GetCurrentUserResponse> for GetMeResponse {
    fn from(response: GetCurrentUserResponse) -> Self {
        Self {
            email: response.email().map(str::to_owned),
            id: response.id(),
            links: SelfLinks::new(&user_self_href(response.id())),
            role: response.role(),
            username: response.username().to_owned(),
        }
    }
}

impl From<GetCurrentUserError> for ApiError {
    fn from(err: GetCurrentUserError) -> Self {
        match err {
            GetCurrentUserError::NoSuchUser => Self::Unauthorized(err.to_string()),
            GetCurrentUserError::Unknown(_) => Self::InternalServerError,
        }
    }
}

#[utoipa::path(
    get,
    operation_id = "get_me",
    path = "/me",
    tag = "user",
    responses(
        (status = OK, body = GetMeResponse, content_type = "application/hal+json", description = "Current user"),
        (
            status = UNAUTHORIZED,
            body = ErrorBody,
            content_type = "application/hal+json",
            description = "Missing or invalid credentials"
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
    description = "Returns the caller's own profile — identifier, username, email and role.",
    summary = "Fetch the current user"
)]
pub(crate) async fn get_me(
    _query: Query<NoParametersQuery>,
    State(state): State<AppState>,
    caller: AuthenticatedUser,
) -> Result<Response, ApiError> {
    let response = state
        .user_use_case_factory()
        .get_current_user()
        .execute(GetCurrentUserCommand::new(caller.user_id()))
        .await?;
    Ok(hal_json(GetMeResponse::from(response)))
}
