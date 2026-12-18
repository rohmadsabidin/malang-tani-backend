use axum::{
    Json,
    extract::rejection::{JsonRejection, PathRejection, QueryRejection},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;

/// Error terpusat. Semua error dikirim sebagai `{"message": "..."}` (format yang dibaca FE/CMS).
#[derive(Debug)]
pub enum AppError {
    BadRequest(String),
    Unauthorized(String),
    NotFound(String),
    Conflict(String),
    TooBusy(String),
    TooLarge(String),
    Internal(String),
}

pub type AppResult<T> = Result<T, AppError>;

impl std::fmt::Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (AppError::BadRequest(m)
        | AppError::Unauthorized(m)
        | AppError::NotFound(m)
        | AppError::Conflict(m)
        | AppError::TooBusy(m)
        | AppError::TooLarge(m)
        | AppError::Internal(m)) = self;
        f.write_str(m)
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            AppError::BadRequest(m) => (StatusCode::BAD_REQUEST, m),
            AppError::Unauthorized(m) => (StatusCode::UNAUTHORIZED, m),
            AppError::NotFound(m) => (StatusCode::NOT_FOUND, m),
            AppError::Conflict(m) => (StatusCode::CONFLICT, m),
            AppError::TooBusy(m) => (StatusCode::TOO_MANY_REQUESTS, m),
            AppError::TooLarge(m) => (StatusCode::PAYLOAD_TOO_LARGE, m),
            AppError::Internal(detail) => {
                tracing::error!("internal error: {detail}");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Terjadi kesalahan pada server.".to_string(),
                )
            }
        };
        (status, Json(json!({ "message": message }))).into_response()
    }
}

impl From<sqlx::Error> for AppError {
    fn from(err: sqlx::Error) -> Self {
        if let sqlx::Error::Database(db) = &err {
            if db.is_unique_violation() {
                let slug = db.constraint().is_some_and(|c| c.contains("slug"));
                return AppError::Conflict(if slug {
                    "Slug sudah dipakai.".into()
                } else {
                    "Data sudah ada.".into()
                });
            }
            if db.is_foreign_key_violation() {
                return AppError::Conflict("Data masih dipakai data lain atau referensinya tidak ada.".into());
            }
        }
        AppError::Internal(err.to_string())
    }
}

impl From<JsonRejection> for AppError {
    fn from(r: JsonRejection) -> Self {
        if r.status() == StatusCode::PAYLOAD_TOO_LARGE {
            return AppError::TooLarge("Isian terlalu besar (maksimal 256 KB).".into());
        }
        AppError::BadRequest(format!("Isian tidak valid: {}", r.body_text()))
    }
}

impl From<QueryRejection> for AppError {
    fn from(_: QueryRejection) -> Self {
        AppError::BadRequest("Parameter pencarian tidak valid.".into())
    }
}

impl From<PathRejection> for AppError {
    fn from(_: PathRejection) -> Self {
        AppError::BadRequest("Parameter alamat tidak valid.".into())
    }
}
