//! Lỗi ở ranh giới HTTP và cách chuyển chúng thành response JSON ổn định.
//!
//! Định dạng lỗi trả cho client:
//!
//! ```json
//! { "error": { "code": "validation_error", "message": "tên phòng không được để trống" } }
//! ```
//!
//! `code` là hợp đồng ổn định cho client; `message` để hiển thị/debug và có thể đổi.
//! Lỗi nội bộ chỉ được log, không bao giờ trả chi tiết (SQL, stack trace...) cho client.

use axum::{
    Json,
    extract::rejection::{JsonRejection, PathRejection, QueryRejection},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;

use crate::domain::ValidationError;

pub type AppResult<T> = Result<T, AppError>;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    /// Dữ liệu vi phạm quy tắc nghiệp vụ.
    #[error(transparent)]
    Validation(#[from] ValidationError),

    /// Request không parse được (JSON sai, path/query sai kiểu, body quá lớn...).
    #[error("{message}")]
    BadRequest { status: StatusCode, message: String },

    #[error("không tìm thấy {0}")]
    NotFound(&'static str),

    #[error(transparent)]
    Database(#[from] sqlx::Error),

    #[error(transparent)]
    Internal(#[from] anyhow::Error),
}

impl AppError {
    fn status_and_code(&self) -> (StatusCode, &'static str) {
        match self {
            Self::Validation(_) => (StatusCode::UNPROCESSABLE_ENTITY, "validation_error"),
            Self::BadRequest { status, .. } => (*status, "bad_request"),
            Self::NotFound(_) => (StatusCode::NOT_FOUND, "not_found"),
            Self::Database(_) | Self::Internal(_) => {
                (StatusCode::INTERNAL_SERVER_ERROR, "internal_error")
            }
        }
    }
}

#[derive(Serialize)]
struct ErrorBody<'a> {
    error: ErrorDetail<'a>,
}

#[derive(Serialize)]
struct ErrorDetail<'a> {
    code: &'a str,
    message: String,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, code) = self.status_and_code();

        let message = if status.is_server_error() {
            // Ghi đầy đủ chuỗi nguyên nhân vào log, chỉ trả thông điệp chung cho client.
            tracing::error!(error = ?self, "lỗi nội bộ khi xử lý request");
            "đã xảy ra lỗi nội bộ".to_owned()
        } else {
            self.to_string()
        };

        (
            status,
            Json(ErrorBody {
                error: ErrorDetail { code, message },
            }),
        )
            .into_response()
    }
}

macro_rules! impl_from_rejection {
    ($($rejection:ty),+ $(,)?) => {$(
        impl From<$rejection> for AppError {
            fn from(rejection: $rejection) -> Self {
                Self::BadRequest {
                    status: rejection.status(),
                    message: rejection.body_text(),
                }
            }
        }
    )+};
}

impl_from_rejection!(JsonRejection, PathRejection, QueryRejection);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_variants_to_status_codes() {
        let cases = [
            (
                AppError::Validation(ValidationError::RoomNameEmpty),
                StatusCode::UNPROCESSABLE_ENTITY,
            ),
            (AppError::NotFound("phòng"), StatusCode::NOT_FOUND),
            (
                AppError::Database(sqlx::Error::PoolTimedOut),
                StatusCode::INTERNAL_SERVER_ERROR,
            ),
            (
                AppError::Internal(anyhow::anyhow!("bí mật nội bộ")),
                StatusCode::INTERNAL_SERVER_ERROR,
            ),
        ];
        for (error, expected) in cases {
            assert_eq!(error.into_response().status(), expected);
        }
    }
}
