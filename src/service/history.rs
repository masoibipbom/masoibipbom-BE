use std::time::Duration;

use sqlx::PgPool;
use tokio::{sync::mpsc, task::JoinHandle};

use crate::{domain::history::GameRecord, repository::games};

pub const MAX_ATTEMPTS: u32 = 3;
pub const RETRY_DELAY: Duration = Duration::from_secs(1);

pub fn spawn_writer(pool: PgPool, mut records: mpsc::Receiver<GameRecord>) -> JoinHandle<()> {
    tokio::spawn(async move {
        while let Some(record) = records.recv().await {
            save_with_retry(&pool, &record).await;
        }
    })
}

pub async fn save_game(pool: &PgPool, record: &GameRecord) -> Result<bool, sqlx::Error> {
    let mut transaction = pool.begin().await?;
    if !games::insert_game(&mut *transaction, record).await? {
        transaction.rollback().await?;
        return Ok(false);
    }
    games::insert_players(&mut *transaction, record).await?;
    games::insert_events(&mut *transaction, record).await?;
    transaction.commit().await?;
    Ok(true)
}

async fn save_with_retry(pool: &PgPool, record: &GameRecord) {
    let game = record.id.as_uuid();
    for attempt in 1..=MAX_ATTEMPTS {
        match save_game(pool, record).await {
            Ok(true) => {
                tracing::info!(%game, room = %record.room_code, "đã lưu lịch sử ván");
                return;
            }
            Ok(false) => {
                tracing::info!(%game, "ván đã có trong lịch sử, bỏ qua");
                return;
            }
            Err(error) if attempt < MAX_ATTEMPTS => {
                tracing::warn!(%game, attempt, %error, "lưu lịch sử ván thất bại, sẽ thử lại");
                tokio::time::sleep(RETRY_DELAY * attempt).await;
            }
            Err(error) => {
                tracing::error!(%game, attempt, %error, "không lưu được lịch sử ván, bỏ bản ghi");
            }
        }
    }
}
