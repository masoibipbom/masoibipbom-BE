use axum::{
    Json,
    extract::{
        rejection::{BytesRejection, JsonRejection, PathRejection, QueryRejection},
        ws::rejection::WebSocketUpgradeRejection,
    },
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;

use crate::{
    domain::{ValidationError, lobby::LobbyError},
    realtime::{FaceError, RegistryError},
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
    Face(#[from] FaceError),

    #[error(transparent)]
    Database(#[from] sqlx::Error),

    #[error(transparent)]
    Internal(#[from] anyhow::Error),
}

impl AppError {
    fn status_and_code(&self) -> (StatusCode, HttpErrorCode) {
        match self {
            Self::Validation(_) => (
                StatusCode::UNPROCESSABLE_ENTITY,
                HttpErrorCode::ValidationError,
            ),
            Self::BadRequest { status, .. } => (*status, HttpErrorCode::BadRequest),
            Self::NotFound(_) => (StatusCode::NOT_FOUND, HttpErrorCode::NotFound),
            Self::OriginNotAllowed => (StatusCode::FORBIDDEN, HttpErrorCode::OriginNotAllowed),
            Self::Conflict(conflict) => (
                StatusCode::CONFLICT,
                match conflict {
                    LobbyError::RoomFull => HttpErrorCode::RoomFull,
                    LobbyError::NicknameTaken => HttpErrorCode::NicknameTaken,
                    LobbyError::GameInProgress => HttpErrorCode::GameInProgress,
                },
            ),
            Self::Face(FaceError::Unauthorized) => {
                (StatusCode::UNAUTHORIZED, HttpErrorCode::Unauthorized)
            }
            Self::Face(FaceError::NotInLobby) => (StatusCode::CONFLICT, HttpErrorCode::NotInLobby),
            Self::Face(FaceError::NoFace) => (StatusCode::NOT_FOUND, HttpErrorCode::NotFound),
            Self::Database(_) | Self::Internal(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                HttpErrorCode::InternalError,
            ),
        }
    }
}

impl From<RegistryError> for AppError {
    fn from(error: RegistryError) -> Self {
        match error {
            RegistryError::NotFound => Self::NotFound("phòng"),
            RegistryError::Lobby(conflict) => Self::Conflict(conflict),
            RegistryError::Face(face) => Self::Face(face),
            RegistryError::NoCodeAvailable => Self::Internal(error.into()),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum HttpErrorCode {
    ValidationError,
    BadRequest,
    NotFound,
    OriginNotAllowed,
    RoomFull,
    NicknameTaken,
    GameInProgress,
    Unauthorized,
    NotInLobby,
    InternalError,
}

#[derive(Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, rename = "HttpErrorBody"))]
struct ErrorBody {
    error: ErrorDetail,
}

#[derive(Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "HttpErrorDetail"))]
struct ErrorDetail {
    code: HttpErrorCode,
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
    BytesRejection,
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
                HttpErrorCode::ValidationError,
            ),
            (
                AppError::NotFound("phòng"),
                StatusCode::NOT_FOUND,
                HttpErrorCode::NotFound,
            ),
            (
                AppError::OriginNotAllowed,
                StatusCode::FORBIDDEN,
                HttpErrorCode::OriginNotAllowed,
            ),
            (
                AppError::Conflict(LobbyError::RoomFull),
                StatusCode::CONFLICT,
                HttpErrorCode::RoomFull,
            ),
            (
                AppError::Conflict(LobbyError::NicknameTaken),
                StatusCode::CONFLICT,
                HttpErrorCode::NicknameTaken,
            ),
            (
                AppError::Conflict(LobbyError::GameInProgress),
                StatusCode::CONFLICT,
                HttpErrorCode::GameInProgress,
            ),
            (
                AppError::Face(FaceError::Unauthorized),
                StatusCode::UNAUTHORIZED,
                HttpErrorCode::Unauthorized,
            ),
            (
                AppError::Face(FaceError::NotInLobby),
                StatusCode::CONFLICT,
                HttpErrorCode::NotInLobby,
            ),
            (
                AppError::Face(FaceError::NoFace),
                StatusCode::NOT_FOUND,
                HttpErrorCode::NotFound,
            ),
            (
                AppError::Database(sqlx::Error::PoolTimedOut),
                StatusCode::INTERNAL_SERVER_ERROR,
                HttpErrorCode::InternalError,
            ),
            (
                AppError::Internal(anyhow::anyhow!("bí mật nội bộ")),
                StatusCode::INTERNAL_SERVER_ERROR,
                HttpErrorCode::InternalError,
            ),
        ];
        for (error, status, code) in cases {
            assert_eq!(error.status_and_code(), (status, code));
            assert_eq!(error.into_response().status(), status);
        }
    }

    #[test]
    fn http_error_codes_serialize_as_contract_strings() {
        let cases = [
            (HttpErrorCode::ValidationError, "validation_error"),
            (HttpErrorCode::BadRequest, "bad_request"),
            (HttpErrorCode::NotFound, "not_found"),
            (HttpErrorCode::OriginNotAllowed, "origin_not_allowed"),
            (HttpErrorCode::RoomFull, "room_full"),
            (HttpErrorCode::NicknameTaken, "nickname_taken"),
            (HttpErrorCode::GameInProgress, "game_in_progress"),
            (HttpErrorCode::Unauthorized, "unauthorized"),
            (HttpErrorCode::NotInLobby, "not_in_lobby"),
            (HttpErrorCode::InternalError, "internal_error"),
        ];
        for (code, expected) in cases {
            assert_eq!(
                serde_json::to_value(code).expect("serialize được"),
                expected
            );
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
            AppError::from(RegistryError::Face(FaceError::NotInLobby)),
            AppError::Face(FaceError::NotInLobby)
        ));
        assert!(matches!(
            AppError::from(RegistryError::NoCodeAvailable),
            AppError::Internal(_)
        ));
    }
}
