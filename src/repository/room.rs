use chrono::{DateTime, Utc};
use sqlx::PgExecutor;
use uuid::Uuid;

use super::decode_error;
use crate::domain::{
    pagination::Page,
    room::{MaxPlayers, NewRoom, Room, RoomName, RoomStatus},
};

/// Danh sách cột dạng literal để ghép bằng `concat!` lúc biên dịch:
/// sqlx 0.9 chỉ nhận câu SQL `&'static str`, tránh vô tình nối chuỗi lúc runtime.
macro_rules! room_columns {
    () => {
        "id, name, max_players, status, created_at"
    };
}

#[derive(sqlx::FromRow)]
struct RoomRow {
    id: Uuid,
    name: String,
    max_players: i16,
    status: String,
    created_at: DateTime<Utc>,
}

impl TryFrom<RoomRow> for Room {
    type Error = sqlx::Error;

    fn try_from(row: RoomRow) -> Result<Self, Self::Error> {
        let max_players = u8::try_from(row.max_players)
            .map_err(decode_error)
            .and_then(|n| MaxPlayers::new(n).map_err(decode_error))?;

        Ok(Self {
            id: row.id,
            name: RoomName::parse(&row.name).map_err(decode_error)?,
            max_players,
            status: row.status.parse::<RoomStatus>().map_err(decode_error)?,
            created_at: row.created_at,
        })
    }
}

pub async fn insert(db: impl PgExecutor<'_>, room: &NewRoom) -> Result<Room, sqlx::Error> {
    let row: RoomRow = sqlx::query_as(concat!(
        "INSERT INTO rooms (id, name, max_players, status) VALUES ($1, $2, $3, $4) RETURNING ",
        room_columns!()
    ))
    .bind(Uuid::now_v7())
    .bind(room.name.as_str())
    .bind(i16::from(room.max_players.get()))
    .bind(RoomStatus::Waiting.as_str())
    .fetch_one(db)
    .await?;

    row.try_into()
}

pub async fn find_by_id(db: impl PgExecutor<'_>, id: Uuid) -> Result<Option<Room>, sqlx::Error> {
    let row: Option<RoomRow> = sqlx::query_as(concat!(
        "SELECT ",
        room_columns!(),
        " FROM rooms WHERE id = $1"
    ))
    .bind(id)
    .fetch_optional(db)
    .await?;

    row.map(Room::try_from).transpose()
}

/// Phòng mới nhất trước; `id` làm tiêu chí phụ để thứ tự ổn định.
pub async fn list(db: impl PgExecutor<'_>, page: Page) -> Result<Vec<Room>, sqlx::Error> {
    let rows: Vec<RoomRow> = sqlx::query_as(concat!(
        "SELECT ",
        room_columns!(),
        " FROM rooms ORDER BY created_at DESC, id DESC LIMIT $1 OFFSET $2"
    ))
    .bind(i64::from(page.limit()))
    .bind(i64::from(page.offset()))
    .fetch_all(db)
    .await?;

    rows.into_iter().map(Room::try_from).collect()
}
