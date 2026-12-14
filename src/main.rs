use anyhow::Context;
use masoibipbom::{config::Config, server, telemetry};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let _ = dotenvy::dotenv();

    let config = Config::from_env().context("cấu hình không hợp lệ")?;
    telemetry::init(config.log_format).context("không khởi tạo được telemetry")?;

    server::run(config).await
}
