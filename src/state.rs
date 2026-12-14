use sqlx::PgPool;

use crate::realtime::RoomRegistry;

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub rooms: RoomRegistry,
}

impl AppState {
    pub fn new(db: PgPool, rooms: RoomRegistry) -> Self {
        Self { db, rooms }
    }
}
