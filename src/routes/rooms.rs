//! API phòng chơi.
//!
//! | Method | Path                 | Mô tả                         |
//! |--------|----------------------|-------------------------------|
//! | POST   | `/api/v1/rooms`      | Tạo phòng → `201` + `Location` |
//! | GET    | `/api/v1/rooms`      | Danh sách (`?limit=&offset=`) |
//! | GET    | `/api/v1/rooms/{id}` | Chi tiết phòng                |

use axum::{
    Json, Router,
    extract::{
        Path, Query, State,
        rejection::{JsonRejection, PathRejection, QueryRejection},
    },
    http::{StatusCode, header},
    response::IntoResponse,
    routing::{get, post},
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    domain::{
        pagination::Page,
        room::{NewRoom, Room},
    },
    error::{AppError, AppResult},
    repository,
    state::AppState,
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/rooms", post(create_room).get(list_rooms))
        .route("/rooms/{id}", get(get_room))
}

// ---------- DTO ----------

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateRoomRequest {
    pub name: String,
    pub max_players: u8,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ListRoomsQuery {
    pub limit: Option<u32>,
    pub offset: Option<u32>,
}

#[derive(Debug, Serialize)]
pub struct RoomResponse {
    pub id: Uuid,
    pub name: String,
    pub max_players: u8,
    pub status: &'static str,
    pub created_at: DateTime<Utc>,
}

impl From<Room> for RoomResponse {
    fn from(room: Room) -> Self {
        Self {
            id: room.id,
            name: room.name.as_str().to_owned(),
            max_players: room.max_players.get(),
            status: room.status.as_str(),
            created_at: room.created_at,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct ListRoomsResponse {
    pub items: Vec<RoomResponse>,
    pub limit: u32,
    pub offset: u32,
}

// ---------- Handler ----------

async fn create_room(
    State(state): State<AppState>,
    payload: Result<Json<CreateRoomRequest>, JsonRejection>,
) -> AppResult<impl IntoResponse> {
    let Json(payload) = payload?;
    let new_room = NewRoom::new(&payload.name, payload.max_players)?;

    let room = repository::room::insert(&state.db, &new_room).await?;
    tracing::info!(room_id = %room.id, "đã tạo phòng");

    let location = format!("/api/v1/rooms/{}", room.id);
    Ok((
        StatusCode::CREATED,
        [(header::LOCATION, location)],
        Json(RoomResponse::from(room)),
    ))
}

async fn list_rooms(
    State(state): State<AppState>,
    query: Result<Query<ListRoomsQuery>, QueryRejection>,
) -> AppResult<Json<ListRoomsResponse>> {
    let Query(query) = query?;
    let page = Page::new(query.limit, query.offset)?;

    let rooms = repository::room::list(&state.db, page).await?;

    Ok(Json(ListRoomsResponse {
        items: rooms.into_iter().map(RoomResponse::from).collect(),
        limit: page.limit(),
        offset: page.offset(),
    }))
}

async fn get_room(
    State(state): State<AppState>,
    id: Result<Path<Uuid>, PathRejection>,
) -> AppResult<Json<RoomResponse>> {
    let Path(id) = id?;

    repository::room::find_by_id(&state.db, id)
        .await?
        .map(|room| Json(room.into()))
        .ok_or(AppError::NotFound("phòng"))
}
