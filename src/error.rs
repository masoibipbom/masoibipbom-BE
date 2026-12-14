use axum::{
    Json,
    extract::{
        rejection::{JsonRejection, PathRejection, QueryRejection},
        ws::rejection::WebSocketUpgradeRejection,
    },
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;

use crate::{
    domain::{ValidationError, lobby::LobbyError},
    realtime::RegistryError,
};

pub type AppResult<T> = Result<T, AppError>;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error(transparent)]
    Validation(#[from] ValidationError),

    #[error("{message}")]
    BadRequest { status: StatusCode, message: String },

    #[error("không tìm thấy {0}")]
    NotFound(&'static str),

    #[error("origin không được phép kết nối")]
    OriginNotAllowed,

    #[error(transparent)]
    Conflict(#[from] LobbyError),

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
            Self::OriginNotAllowed => (StatusCode::FORBIDDEN, "origin_not_allowed"),
            Self::Conflict(conflict) => (
                StatusCode::CONFLICT,
                match conflict {
                    LobbyError::RoomFull => "room_full",
                    LobbyError::NicknameTaken => "nickname_taken",
                    LobbyError::GameInProgress => "game_in_progress",
                },
            ),
            Self::Database(_) | Self::Internal(_) => {
                (StatusCode::INTERNAL_SERVER_ERROR, "internal_error")
            }
        }
    }
}

impl From<RegistryError> for AppError {
    fn from(error: RegistryError) -> Self {
        match error {
            RegistryError::NotFound => Self::NotFound("phòng"),
            RegistryError::Lobby(conflict) => Self::Conflict(conflict),
            RegistryError::NoCodeAvailable => Self::Internal(error.into()),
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

impl_from_rejection!(
    JsonRejection,
    PathRejection,
    QueryRejection,
    WebSocketUpgradeRejection
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_variants_to_status_codes() {
        let cases = [
            (
                AppError::Validation(ValidationError::NicknameEmpty),
                StatusCode::UNPROCESSABLE_ENTITY,
                "validation_error",
            ),
            (
                AppError::NotFound("phòng"),
                StatusCode::NOT_FOUND,
                "not_found",
            ),
            (
                AppError::OriginNotAllowed,
                StatusCode::FORBIDDEN,
                "origin_not_allowed",
            ),
            (
                AppError::Conflict(LobbyError::RoomFull),
                StatusCode::CONFLICT,
                "room_full",
            ),
            (
                AppError::Conflict(LobbyError::NicknameTaken),
                StatusCode::CONFLICT,
                "nickname_taken",
            ),
            (
                AppError::Conflict(LobbyError::GameInProgress),
                StatusCode::CONFLICT,
                "game_in_progress",
            ),
            (
                AppError::Database(sqlx::Error::PoolTimedOut),
                StatusCode::INTERNAL_SERVER_ERROR,
                "internal_error",
            ),
            (
                AppError::Internal(anyhow::anyhow!("bí mật nội bộ")),
                StatusCode::INTERNAL_SERVER_ERROR,
                "internal_error",
            ),
        ];
        for (error, status, code) in cases {
            assert_eq!(error.status_and_code(), (status, code));
            assert_eq!(error.into_response().status(), status);
        }
    }

    #[test]
    fn maps_registry_errors() {
        assert!(matches!(
            AppError::from(RegistryError::NotFound),
            AppError::NotFound(_)
        ));
        assert!(matches!(
            AppError::from(RegistryError::Lobby(LobbyError::RoomFull)),
            AppError::Conflict(LobbyError::RoomFull)
        ));
        assert!(matches!(
            AppError::from(RegistryError::NoCodeAvailable),
            AppError::Internal(_)
        ));
    }
}
