use axum::{http::StatusCode, response::IntoResponse};
use thiserror::Error;
use serde::Serialize;
use axum::Json;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("Missing authorization header")]
    MissingAuthorization,
    #[error("Invalid credentials")]
    InvalidCredentials,
    #[error("Asset does not exist")]
    AssetDoesNotExist,
    #[error("User does not exist")]
    UserDoesNotExist,
    #[error("This user is already registered")]
    UsernameTaken,
    #[error(transparent)]
    Database(#[from] sqlx::Error),
    #[error(transparent)]
    Template(#[from] askama::Error),
    #[error(transparent)]
    JwtError(#[from] jwt_simple::Error),
}

#[derive(Serialize)]
pub struct ErrorResponse {
    pub error: String,
}

impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        let error_response = ErrorResponse {
            error: self.to_string(),
        };
        let status = match self{
            Self::AssetDoesNotExist=>StatusCode::BAD_REQUEST,
            Self::InvalidCredentials=>StatusCode::UNAUTHORIZED,
            Self::MissingAuthorization=>StatusCode::NOT_FOUND,
            Self::UsernameTaken=>StatusCode::CONFLICT,
            Self::Template(_) => StatusCode::INTERNAL_SERVER_ERROR,
            Self::Database(_) => StatusCode::INTERNAL_SERVER_ERROR,
            Self::UserDoesNotExist => StatusCode::NOT_FOUND,
            Self::JwtError(_) => StatusCode::INTERNAL_SERVER_ERROR,
        };
        (status,Json(error_response)).into_response()
    }
}   