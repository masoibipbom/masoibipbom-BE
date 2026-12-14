//! Lớp HTTP: khai báo route, DTO request/response và handler.
//!
//! Handler chỉ làm 3 việc: nhận input (map lỗi parse sang [`AppError`]),
//! tạo kiểu domain có kiểm tra, gọi repository rồi trả DTO.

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
