//! Kết nối PostgreSQL và migration.

use sqlx::{PgPool, migrate::Migrator, postgres::PgPoolOptions};

use crate::config::DatabaseConfig;

/// Migration được nhúng vào binary lúc biên dịch từ thư mục `migrations/`.
pub static MIGRATOR: Migrator = sqlx::migrate!("./migrations");

/// Tạo pool và mở thử một kết nối để lỗi cấu hình lộ ra ngay khi khởi động.
pub async fn connect(config: &DatabaseConfig) -> Result<PgPool, sqlx::Error> {
    pool_options(config).connect(config.url.expose()).await
}

/// Tạo pool nhưng chưa kết nối (dùng cho test không cần DB thật).
pub fn connect_lazy(config: &DatabaseConfig) -> Result<PgPool, sqlx::Error> {
    pool_options(config).connect_lazy(config.url.expose())
}

pub async fn migrate(pool: &PgPool) -> Result<(), sqlx::migrate::MigrateError> {
    MIGRATOR.run(pool).await
}

fn pool_options(config: &DatabaseConfig) -> PgPoolOptions {
    PgPoolOptions::new()
        .max_connections(config.max_connections)
        .acquire_timeout(config.acquire_timeout)
}
