//! The `post_register` handler: register a new user.

use axum::extract::{Query, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::Response;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::application::port::{RegisterUserCommand, RegisterUserError, RegisterUserResponse};
use crate::domain::NumericID;
use crate::domain::model::Role;
use crate::infrastructure::inbound::rest::handler::user::user_self_href;
use crate::infrastructure::inbound::rest::handler::{JsonObject, NoParametersQuery};
use crate::infrastructure::inbound::rest::middleware::AuthenticatedUser;
use crate::infrastructure::inbound::rest::{
    ApiError, AppState, ErrorBody, SelfLinks, UriReference, hal_json,
};

#[derive(Debug, Deserialize, ToSchema)]
#[schema(
    description = "Payload to register a new user.\n\nThe requested `role` is granted only when the caller holds the matching\npermission: `user.create_admin` for an `Admin` account and `user.create`\nfor a `Standard` one. The default presets grant `user.create` to Admin and\nRoot and `user.create_admin` to the Root Admin only, and a per-user\noverride can change either."
)]
#[non_exhaustive]
pub(crate) struct RegisterRequest {
    #[schema(format = "email", min_length = 1)]
    pub email: Option<String>,
    #[schema(write_only, min_length = 8, pattern = r"[^A-Za-z0-9]")]
    pub password: String,
    #[schema(value_type = Role)]
    pub role: String,
    #[schema(
        min_length = 4,
        max_length = 100,
        pattern = r"^[^\s\u0085\x00]+$",
        example = json!("aliceSmith")
    )]
    pub username: String,
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(description = "User created by a successful registration.")]
#[non_exhaustive]
struct RegisterResponse {
    #[schema(format = "email")]
    pub email: Option<String>,
    pub id: NumericID,
    #[serde(rename = "_links")]
    pub links: SelfLinks,
    pub role: Role,
    pub username: String,
}

impl From<RegisterUserResponse> for RegisterResponse {
    fn from(response: RegisterUserResponse) -> Self {
        Self {
            email: response.email().map(str::to_owned),
            id: response.id(),
            links: SelfLinks::new(&user_self_href(response.id())),
            role: response.role(),
            username: response.username().to_owned(),
        }
    }
}

impl From<RegisterUserError> for ApiError {
    fn from(err: RegisterUserError) -> Self {
        match err {
            RegisterUserError::Forbidden => Self::Forbidden(err.to_string()),
            RegisterUserError::NoSuchCaller => Self::Unauthorized(err.to_string()),
            RegisterUserError::InvalidEmail
            | RegisterUserError::InvalidPassword
            | RegisterUserError::InvalidUsername => Self::UnprocessableEntity(err.to_string()),
            RegisterUserError::Unknown(_) => Self::InternalServerError,
            RegisterUserError::UsernameAlreadyExists
            | RegisterUserError::EmailAlreadyExists
            | RegisterUserError::UserAlreadyExists => Self::Conflict(err.to_string()),
        }
    }
}

#[utoipa::path(
    post,
    operation_id = "post_register",
    path = "/register",
    tag = "identity",
    request_body = RegisterRequest,
    responses(
        (
            status = CREATED,
            body = RegisterResponse,
            content_type = "application/hal+json",
            headers(
                ("Location" = inline(UriReference), description = "URI of the newly registered user"),
            ),
            description = "User registered",
        ),
        (
            status = BAD_REQUEST,
            body = ErrorBody,
            content_type = "application/hal+json",
            description = "Malformed request body"
        ),
        (
            status = UNAUTHORIZED,
            body = ErrorBody,
            content_type = "application/hal+json",
            description = "Missing or invalid credentials"
        ),
        (
            status = PAYLOAD_TOO_LARGE,
            body = ErrorBody,
            content_type = "application/hal+json",
            description = "The request body exceeds the maximum allowed size"
        ),
        (
            status = UNSUPPORTED_MEDIA_TYPE,
            body = ErrorBody,
            content_type = "application/hal+json",
            description = "The request body is not application/json"
        ),
        (
            status = UNPROCESSABLE_ENTITY,
            body = ErrorBody,
            content_type = "application/hal+json",
            description = "The request body does not match the expected schema, or the username, email or password fails validation"
        ),
        (
            status = FORBIDDEN,
            body = ErrorBody,
            content_type = "application/hal+json",
            description = "Insufficient privileges to register the requested role"
        ),
        (
            status = CONFLICT,
            body = ErrorBody,
            content_type = "application/hal+json",
            description = "Username or email is already taken"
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
    description = "Creating a `Standard` account requires `user.create`; creating an `Admin`\naccount requires `user.create_admin`. A caller that does not hold the\nmatching permission receives `403` and creates nothing, and a token naming\na deleted account receives `401`.",
    summary = "Register a new user"
)]
pub(crate) async fn post_register(
    _query: Query<NoParametersQuery>,
    State(state): State<AppState>,
    caller: AuthenticatedUser,
    payload: JsonObject<RegisterRequest>,
) -> Result<Response, ApiError> {
    let request = payload.into_inner();
    let role = Role::from_wire(&request.role).ok_or_else(|| ApiError::reject_enum("role"))?;
    let response = state
        .identity_use_case_factory()
        .register_user()
        .execute(RegisterUserCommand::new(
            caller.user_id(),
            request.username,
            request.email,
            request.password,
            role,
        ))
        .await?;
    let body = RegisterResponse::from(response);
    let location = body.links.self_link.href.clone();
    let mut http_response = hal_json(body);
    *http_response.status_mut() = StatusCode::CREATED;
    http_response.headers_mut().insert(
        header::LOCATION,
        HeaderValue::from_str(&location).map_err(|_| ApiError::InternalServerError)?,
    );
    Ok(http_response)
}
