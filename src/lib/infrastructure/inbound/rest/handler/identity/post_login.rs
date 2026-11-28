//! The `post_login` handler: authenticate a user.

use std::fmt::{Debug, Formatter, Result as FmtResult};

use axum::extract::{Query, State};
use axum::http::{HeaderValue, header};
use axum::response::{IntoResponse as _, Response};
use serde::{Deserialize, Serialize};
use tracing::warn;
use utoipa::ToSchema;

use crate::application::port::{LoginUserCommand, LoginUserError};
use crate::domain::port::IssuedToken;
use crate::infrastructure::inbound::rest::handler::{JsonObject, NoParametersQuery};
use crate::infrastructure::inbound::rest::{ApiError, AppState, ErrorBody, SelfLinks, hal_json};

#[derive(Deserialize, ToSchema)]
#[schema(description = "Payload to authenticate a user.")]
#[non_exhaustive]
pub(crate) struct LoginRequest {
    #[schema(write_only)]
    pub identifier: String,
    #[schema(write_only)]
    pub password: String,
}

impl Debug for LoginRequest {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.debug_struct("LoginRequest")
            .field("password", &"**")
            .field("identifier", &"**")
            .finish_non_exhaustive()
    }
}

#[derive(Serialize, ToSchema)]
#[schema(description = "Token issued by a successful authentication or regeneration.")]
#[non_exhaustive]
pub(crate) struct LoginResponse {
    pub access_token: String,
    pub expires_in: u64,
    #[serde(rename = "_links")]
    pub links: SelfLinks,
    pub token_type: String,
}

impl Debug for LoginResponse {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.debug_struct("LoginResponse")
            .field("access_token", &"**")
            .field("expires_in", &self.expires_in)
            .field("token_type", &self.token_type)
            .finish_non_exhaustive()
    }
}

impl From<IssuedToken> for LoginResponse {
    fn from(response: IssuedToken) -> Self {
        Self {
            access_token: response.value().to_owned(),
            expires_in: response.expires_in(),
            links: SelfLinks::new("/api/v1/identity/login"),
            token_type: "bearer".to_owned(),
        }
    }
}

impl From<LoginUserError> for ApiError {
    fn from(err: LoginUserError) -> Self {
        match err {
            LoginUserError::InvalidPassword | LoginUserError::InvalidIdentifier => {
                Self::Unauthorized("invalid credentials".to_owned())
            }
            LoginUserError::RateLimited(wait) => Self::TooManyRequests(format!(
                "too many authentication attempts; retry in {} seconds",
                wait.as_secs().max(1)
            )),
            LoginUserError::Unknown(_) => Self::InternalServerError,
        }
    }
}

#[utoipa::path(
    post,
    operation_id = "post_login",
    path = "/login",
    tag = "identity",
    request_body = LoginRequest,
    responses(
        (
            status = OK,
            body = LoginResponse,
            content_type = "application/hal+json",
            description = "User authenticated",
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
            description = "Invalid credentials"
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
            description = "The request body does not match the expected schema"
        ),
        (
            status = PAYLOAD_TOO_LARGE,
            body = ErrorBody,
            content_type = "application/hal+json",
            description = "The request body exceeds the maximum allowed size"
        ),
        (
            status = TOO_MANY_REQUESTS,
            body = ErrorBody,
            content_type = "application/hal+json",
            description = "Too many login attempts",
            headers(
                ("Retry-After" = u64, description = "Seconds before the next login attempt is permitted")
            )
        ),
        (
            status = INTERNAL_SERVER_ERROR,
            body = ErrorBody,
            content_type = "application/hal+json",
            description = "Unexpected error"
        ),
    ),
    security(()),
    description = "The caller presents a username or an email address, and a password. On success the endpoint\nreturns an access token to present in the `Authorization` header of\nsubsequent requests, together with the number of seconds it stays valid.",
    summary = "Authenticate a user"
)]
pub(crate) async fn post_login(
    _query: Query<NoParametersQuery>,
    State(state): State<AppState>,
    payload: JsonObject<LoginRequest>,
) -> Result<Response, ApiError> {
    let request = payload.into_inner();
    match state
        .identity_use_case_factory()
        .login_user()
        .execute(LoginUserCommand::new(request.identifier, request.password))
        .await
    {
        Ok(response) => Ok(hal_json(LoginResponse::from(response))),
        Err(LoginUserError::RateLimited(wait)) => {
            warn!(
                target: "security",
                event = "rate_limit_exceeded",
                route = "identity.login",
                reason = "quota_exceeded",
                "rejected a rate-limited login attempt"
            );
            let mut response =
                ApiError::TooManyRequests("too many requests".to_owned()).into_response();
            if let Ok(value) = HeaderValue::from_str(&wait.as_secs().max(1).to_string()) {
                response.headers_mut().insert(header::RETRY_AFTER, value);
            }
            Ok(response)
        }
        Err(error) => Err(error.into()),
    }
}
