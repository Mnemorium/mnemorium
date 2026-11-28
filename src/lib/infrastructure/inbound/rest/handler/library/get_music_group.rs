//! The `get_music_group` handler: fetch a music group.

use axum::extract::{Path, Query, State};
use axum::response::Response;

use crate::application::port::GetMusicGroupCommand;
use crate::domain::NumericID;
use crate::infrastructure::inbound::rest::handler::NoParametersQuery;
use crate::infrastructure::inbound::rest::handler::library::{MusicGroupResponse, parse_group_id};
use crate::infrastructure::inbound::rest::middleware::AuthenticatedUser;
use crate::infrastructure::inbound::rest::{ApiError, AppState, ErrorBody, hal_json};

#[utoipa::path(
    get,
    operation_id = "get_music_group",
    path = "/music/group/{group_id}",
    tag = "library",
    params(
        ("group_id" = NumericID, Path, description = "Identifier of the group to fetch"),
    ),
    responses(
        (
            status = OK,
            body = MusicGroupResponse,
            content_type = "application/hal+json",
            description = "Group found"
        ),
        (
            status = BAD_REQUEST,
            body = ErrorBody,
            content_type = "application/hal+json",
            description = "Invalid music group identifier"
        ),
        (
            status = UNAUTHORIZED,
            body = ErrorBody,
            content_type = "application/hal+json",
            description = "Missing or invalid credentials"
        ),
        (
            status = NOT_FOUND,
            body = ErrorBody,
            content_type = "application/hal+json",
            description = "Unknown or inaccessible music group"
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
    description = "Any authenticated caller with library access may read a group; the group is\nnot owned and carries no visibility flag. A caller whose library access is\n`NONE` sees the same `404` as an unknown identifier.",
    summary = "Fetch a music group"
)]
pub(crate) async fn get_music_group(
    _query: Query<NoParametersQuery>,
    Path(group_id_value): Path<String>,
    State(state): State<AppState>,
    caller: AuthenticatedUser,
) -> Result<Response, ApiError> {
    let group_id = parse_group_id(&group_id_value)?;
    let response = state
        .library_use_case_factory()
        .get_music_group()
        .execute(GetMusicGroupCommand::new(caller.user_id(), group_id))
        .await?;
    Ok(hal_json(MusicGroupResponse::from(&response)))
}
