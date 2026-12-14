//! Trạng thái dùng chung cho mọi handler.

use sqlx::PgPool;

/// Clone rẻ: `PgPool` bên trong đã là `Arc`.
#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
}

impl AppState {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }
}
