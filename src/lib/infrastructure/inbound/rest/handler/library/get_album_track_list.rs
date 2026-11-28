//! The `get_album_track_list` handler: list the tracks of a music album medium.

use axum::extract::{Path, Query, State};
use axum::response::Response;

use crate::application::port::ListAlbumTracksCommand;
use crate::domain::NumericID;
use crate::infrastructure::inbound::rest::handler::NoParametersQuery;
use crate::infrastructure::inbound::rest::handler::library::{
    TrackListResponse, TrackResponse, parse_album_id, parse_index,
};
use crate::infrastructure::inbound::rest::middleware::AuthenticatedUser;
use crate::infrastructure::inbound::rest::{ApiError, AppState, ErrorBody, SelfLinks, hal_json};

#[utoipa::path(
    get,
    operation_id = "get_album_track_list",
    path = "/music/album/{album_id}/medium/{medium_index}/track",
    tag = "library",
    params(
        ("album_id" = NumericID, Path, description = "Identifier of the album whose medium's tracks are listed"),
        ("medium_index" = u8, Path, description = "Album-scoped index of the medium whose tracks are listed", maximum = 255u8),
    ),
    responses(
        (
            status = OK,
            body = TrackListResponse,
            content_type = "application/hal+json",
            description = "Tracks of the album medium"
        ),
        (
            status = BAD_REQUEST,
            body = ErrorBody,
            content_type = "application/hal+json",
            description = "Invalid music album identifier or medium index"
        ),
        (
            status = UNPROCESSABLE_ENTITY,
            body = ErrorBody,
            content_type = "application/hal+json",
            description = "The medium index is outside the 8-bit range"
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
            description = "Unknown or inaccessible music album, or a medium the album does not hold"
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
    description = "Any authenticated caller may read a medium's tracks; the album is not owned\nand carries no visibility flag. The collection is returned in play order,\nordered by ascending track index.",
    summary = "List the tracks of a music album medium"
)]
pub(crate) async fn get_album_track_list(
    _query: Query<NoParametersQuery>,
    Path((album_id_value, medium_index_value)): Path<(String, String)>,
    State(state): State<AppState>,
    caller: AuthenticatedUser,
) -> Result<Response, ApiError> {
    let album_id = parse_album_id(&album_id_value)?;
    let medium_index = parse_index(
        &medium_index_value,
        "medium_index",
        "invalid music medium index",
    )?;
    let response = state
        .library_use_case_factory()
        .list_album_tracks()
        .execute(ListAlbumTracksCommand::new(
            caller.user_id(),
            album_id,
            medium_index,
        ))
        .await?;
    let body = TrackListResponse {
        items: response.tracks().iter().map(TrackResponse::from).collect(),
        links: SelfLinks::new(&format!(
            "/api/v1/library/music/album/{album_id}/medium/{medium_index}/track"
        )),
    };
    Ok(hal_json(body))
}
