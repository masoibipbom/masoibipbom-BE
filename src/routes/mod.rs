mod health;
mod rooms;

use axum::Router;

use crate::{error::AppError, state::AppState};

pub fn router() -> Router<AppState> {
    Router::new()
        .merge(health::router())
        .nest("/api/v1", api_v1())
        .fallback(not_found)
}

fn api_v1() -> Router<AppState> {
    Router::new().merge(rooms::router())
}

async fn not_found() -> AppError {
    AppError::NotFound("đường dẫn")
}
