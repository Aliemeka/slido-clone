use axum::http::StatusCode;
use axum::response::{IntoResponse, Json, Response};
use serde_json::json;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("Missing environment variable: {0}")]
    MissingEnvVar(String),
    #[error("Can not process the value for {0}:{0}")]
    UnProcessableEntity(String, String),
    #[error("Database error: {0}")]
    DatabaseError(String),
    #[error("Not found: {0}")]
    NotFound(String),
    #[error("Unauthorized: {0}")]
    Unauthorized(String),
    #[error("Internal server error: {0}")]
    InternalServerError(String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match &self {
            AppError::NotFound(msg) => (StatusCode::NOT_FOUND, msg.clone()),
            AppError::Unauthorized(msg) => (StatusCode::UNAUTHORIZED, msg.clone()),
            AppError::DatabaseError(msg)
            | AppError::InternalServerError(msg)
            | AppError::MissingEnvVar(msg) => (StatusCode::INTERNAL_SERVER_ERROR, msg.clone()),

            AppError::UnProcessableEntity(field, msg) => (
                StatusCode::UNPROCESSABLE_ENTITY,
                format!("{}: {}", field, msg),
            ),
        };
        (status, Json(json!({ "error": message }))).into_response()
    }
}
