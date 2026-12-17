use axum::{
    Json, Router,
    body::Bytes,
    extract::{
        Path, State,
        rejection::{BytesRejection, JsonRejection, PathRejection},
        ws::{WebSocketUpgrade, rejection::WebSocketUpgradeRejection},
    },
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
    routing::{get, post, put},
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    domain::{
        face::FacePhoto,
        game::player::PlayerId,
        lobby::{Credentials, Nickname, RoomCode},
    },
    error::{AppError, AppResult},
    realtime::{
        FaceError, RoomStatusView,
        connection::{self, MAX_FRAME_BYTES},
    },
    state::AppState,
};

const FACE_CONTENT_TYPE: &str = "image/jpeg";

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/rooms", post(create_room))
        .route("/rooms/{code}", get(get_room))
        .route("/rooms/{code}/players", post(join_room))
        .route("/rooms/{code}/face", put(upload_face).delete(delete_face))
        .route("/rooms/{code}/players/{player_id}/face", get(get_face))
        .route("/rooms/{code}/ws", get(room_socket))
}

#[derive(Debug, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(deny_unknown_fields)]
pub struct NicknameRequest {
    pub nickname: String,
}

#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct CreateRoomResponse {
    pub code: String,
    pub player_id: Uuid,
    pub token: String,
}

#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct JoinRoomResponse {
    pub player_id: Uuid,
    pub token: String,
}

impl From<Credentials> for JoinRoomResponse {
    fn from(credentials: Credentials) -> Self {
        Self {
            player_id: credentials.player_id.as_uuid(),
            token: credentials.token.expose().to_owned(),
        }
    }
}

#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct RoomInfoResponse {
    pub code: String,
    pub status: RoomStatusView,
    pub player_count: u8,
    pub max_players: u8,
}

async fn create_room(
    State(state): State<AppState>,
    payload: Result<Json<NicknameRequest>, JsonRejection>,
) -> AppResult<(StatusCode, Json<CreateRoomResponse>)> {
    let Json(payload) = payload?;
    let nickname = Nickname::parse(&payload.nickname)?;

    let (code, credentials) = state.rooms.create(nickname)?;
    let JoinRoomResponse { player_id, token } = credentials.into();

    Ok((
        StatusCode::CREATED,
        Json(CreateRoomResponse {
            code: code.to_string(),
            player_id,
            token,
        }),
    ))
}

async fn join_room(
    State(state): State<AppState>,
    code: Result<Path<String>, PathRejection>,
    payload: Result<Json<NicknameRequest>, JsonRejection>,
) -> AppResult<(StatusCode, Json<JoinRoomResponse>)> {
    let code = room_code(code?)?;
    let Json(payload) = payload?;
    let nickname = Nickname::parse(&payload.nickname)?;

    let credentials = state.rooms.join(&code, nickname).await?;
    Ok((StatusCode::CREATED, Json(credentials.into())))
}

async fn get_room(
    State(state): State<AppState>,
    code: Result<Path<String>, PathRejection>,
) -> AppResult<Json<RoomInfoResponse>> {
    let code = room_code(code?)?;
    let info = state.rooms.info(&code).await?;

    Ok(Json(RoomInfoResponse {
        code: info.code.to_string(),
        status: info.status.into(),
        player_count: info.player_count,
        max_players: info.max_players,
    }))
}

async fn room_socket(
    State(state): State<AppState>,
    headers: HeaderMap,
    code: Result<Path<String>, PathRejection>,
    upgrade: Result<WebSocketUpgrade, WebSocketUpgradeRejection>,
) -> AppResult<Response> {
    let origin = headers
        .get(header::ORIGIN)
        .and_then(|value| value.to_str().ok());
    if !state.ws_origin_allowed(origin) {
        return Err(AppError::OriginNotAllowed);
    }

    let code = room_code(code?)?;
    if !state.rooms.contains(&code) {
        return Err(AppError::NotFound("phòng"));
    }

    let rooms = state.rooms.clone();
    Ok(upgrade?
        .max_message_size(MAX_FRAME_BYTES)
        .max_frame_size(MAX_FRAME_BYTES)
        .on_upgrade(move |socket| connection::serve(socket, rooms, code)))
}

async fn upload_face(
    State(state): State<AppState>,
    headers: HeaderMap,
    code: Result<Path<String>, PathRejection>,
    body: Result<Bytes, BytesRejection>,
) -> AppResult<StatusCode> {
    let code = room_code(code?)?;
    if !is_jpeg_content(&headers) {
        return Err(AppError::BadRequest {
            status: StatusCode::UNSUPPORTED_MEDIA_TYPE,
            message: format!("Content-Type phải là {FACE_CONTENT_TYPE}"),
        });
    }
    let token = bearer_token(&headers)?;
    let photo = FacePhoto::parse(&body?)?;
    state.rooms.set_face(&code, token, Some(photo)).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn delete_face(
    State(state): State<AppState>,
    headers: HeaderMap,
    code: Result<Path<String>, PathRejection>,
) -> AppResult<StatusCode> {
    let code = room_code(code?)?;
    let token = bearer_token(&headers)?;
    state.rooms.set_face(&code, token, None).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn get_face(
    State(state): State<AppState>,
    headers: HeaderMap,
    path: Result<Path<(String, String)>, PathRejection>,
) -> AppResult<Response> {
    let Path((code, player)) = path?;
    let code = RoomCode::parse(&code).ok_or(AppError::NotFound("phòng"))?;
    let player = Uuid::parse_str(&player)
        .map(PlayerId::from_uuid)
        .map_err(|_| AppError::Face(FaceError::NoFace))?;
    let token = bearer_token(&headers)?;
    let photo = state.rooms.face(&code, token, player).await?;
    Ok((
        [
            (header::CONTENT_TYPE, FACE_CONTENT_TYPE),
            (header::CACHE_CONTROL, "private, no-store"),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        ],
        Bytes::copy_from_slice(photo.bytes()),
    )
        .into_response())
}

fn is_jpeg_content(headers: &HeaderMap) -> bool {
    headers
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(';').next())
        .is_some_and(|mime| mime.trim().eq_ignore_ascii_case(FACE_CONTENT_TYPE))
}

fn bearer_token(headers: &HeaderMap) -> AppResult<String> {
    headers
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        .map(str::trim)
        .filter(|token| !token.is_empty())
        .map(str::to_owned)
        .ok_or(AppError::Face(FaceError::Unauthorized))
}

fn room_code(Path(raw): Path<String>) -> AppResult<RoomCode> {
    RoomCode::parse(&raw).ok_or(AppError::NotFound("phòng"))
}
