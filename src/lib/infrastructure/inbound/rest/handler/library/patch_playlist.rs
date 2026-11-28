//! The `patch_playlist` handler: update a music playlist.

use axum::extract::{Path, Query, State};
use axum::response::Response;
use serde::Deserialize;
use utoipa::ToSchema;

use crate::application::FieldUpdate;
use crate::application::port::UpdatePlaylistCommand;
use crate::domain::NumericID;
use crate::infrastructure::inbound::rest::handler::library::{
    PlaylistResponse, deserialize_field_update, parse_playlist_id,
};
use crate::infrastructure::inbound::rest::handler::{JsonObject, NoParametersQuery};
use crate::infrastructure::inbound::rest::middleware::AuthenticatedUser;
use crate::infrastructure::inbound::rest::{ApiError, AppState, ErrorBody, hal_json};

#[derive(Debug, Deserialize, ToSchema)]
#[schema(description = "A recording to append to a playlist.")]
#[non_exhaustive]
pub(crate) struct AddPlaylistTrackRequest {
    pub recording_id: NumericID,
}

#[derive(Debug, Deserialize, ToSchema)]
#[schema(
    description = "Payload to update a playlist's metadata and/or append a recording.\n\nEvery field is optional. `name` and `cover_image_id` require `EditMetadata`\non the playlist, and a named cover must be a viewable image; `is_public`\nrequires `ManagePermissions`; `add_track`\nrequires `CreateChild` for a music recording on the playlist and\n`ViewMetadata` on the recording. A request that fails one check is rejected\nas a whole."
)]
#[non_exhaustive]
pub(crate) struct PatchPlaylistRequest {
    pub add_track: Option<AddPlaylistTrackRequest>,
    #[serde(default, deserialize_with = "deserialize_field_update")]
    #[schema(value_type = Option<NumericID>, nullable = true, example = 1)]
    pub cover_image_id: FieldUpdate<NumericID>,
    pub is_public: Option<bool>,
    #[schema(
        min_length = 1,
        max_length = 100,
        pattern = r"^[^\s\u0085](?:[\s\S]*[^\s\u0085])?$"
    )]
    pub name: Option<String>,
}

#[utoipa::path(
    patch,
    operation_id = "patch_playlist",
    path = "/music/playlist/{playlist_id}",
    tag = "library",
    params(
        ("playlist_id" = NumericID, Path, description = "Identifier of the playlist"),
    ),
    request_body = PatchPlaylistRequest,
    responses(
        (
            status = OK,
            body = PlaylistResponse,
            content_type = "application/hal+json",
            description = "Playlist updated"
        ),
        (
            status = BAD_REQUEST,
            body = ErrorBody,
            content_type = "application/hal+json",
            description = "Invalid playlist identifier or malformed body"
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
            status = FORBIDDEN,
            body = ErrorBody,
            content_type = "application/hal+json",
            description = "The caller can read the playlist but may not change its metadata or moderate its tracks"
        ),
        (
            status = NOT_FOUND,
            body = ErrorBody,
            content_type = "application/hal+json",
            description = "Unknown or invisible playlist"
        ),
        (
            status = CONFLICT,
            body = ErrorBody,
            content_type = "application/hal+json",
            description = "Duplicate playlist name or duplicate recording"
        ),
        (
            status = UNPROCESSABLE_ENTITY,
            body = ErrorBody,
            content_type = "application/hal+json",
            description = "Invalid name or unknown recording"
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
    description = "Omitted fields stay unchanged. `name`, `is_public` and `cover_image_id`\nrequire `EditMetadata` on the playlist, and a named cover must be a viewable\nimage; adding a track requires\n`CreateChild` for a music recording on the playlist and `ViewMetadata` on\nthe recording. The request is atomic: a rejected field applies nothing.",
    summary = "Update a music playlist"
)]
pub(crate) async fn patch_playlist(
    _query: Query<NoParametersQuery>,
    Path(playlist_id_value): Path<String>,
    State(state): State<AppState>,
    caller: AuthenticatedUser,
    payload: JsonObject<PatchPlaylistRequest>,
) -> Result<Response, ApiError> {
    let playlist_id = parse_playlist_id(&playlist_id_value)?;
    let request = payload.into_inner();
    let response = state
        .library_use_case_factory()
        .update_playlist()
        .execute(UpdatePlaylistCommand::new(
            caller.user_id(),
            playlist_id,
            request.name,
            request.is_public,
            request.add_track.map(|add_track| add_track.recording_id),
            request.cover_image_id,
        ))
        .await?;
    Ok(hal_json(PlaylistResponse::from_playlist(
        response.playlist(),
    )))
}
