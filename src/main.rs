//! Điểm khởi động binary: nạp cấu hình, bật telemetry rồi chạy HTTP server.

use anyhow::Context;
use masoibipbom::{config::Config, server, telemetry};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // `.env` chỉ dành cho môi trường dev; thiếu file không phải lỗi.
    let _ = dotenvy::dotenv();

    let config = Config::from_env().context("cấu hình không hợp lệ")?;
    telemetry::init(config.log_format).context("không khởi tạo được telemetry")?;

    server::run(config).await
}
