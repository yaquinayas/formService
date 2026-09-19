use actix_web::{HttpResponse, ResponseError, http::StatusCode};
use thiserror::Error;

use crate::response::api_error::ApiError;
use crate::response::api_response::ApiResponse;

#[derive(Debug, Error)]
pub enum AppError {

    #[error("Validation error: {0}")]
    Validation(String),

    #[error("Resource not found: {0}")]
    NotFound(String),

    #[error("Unauthorized")]
    Unauthorized,

    #[error("Forbidden")]
    Forbidden,

    #[error("Conflict: {0}")]
    Conflict(String),

    #[error("Internal server error")]
    Internal,
}

impl ResponseError for AppError {

    fn status_code(&self) -> StatusCode {
        match self {
            AppError::Validation(_) => StatusCode::BAD_REQUEST,
            AppError::NotFound(_) => StatusCode::NOT_FOUND,
            AppError::Unauthorized => StatusCode::UNAUTHORIZED,
            AppError::Forbidden => StatusCode::FORBIDDEN,
            AppError::Conflict(_) => StatusCode::CONFLICT,
            AppError::Internal => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    fn error_response(&self) -> HttpResponse {

        let (code, message) = match self {
            AppError::Validation(msg) => ("VALIDATION_ERROR", msg.clone()),
            AppError::NotFound(msg) => ("NOT_FOUND", msg.clone()),
            AppError::Unauthorized => ("UNAUTHORIZED", "Unauthorized".into()),
            AppError::Forbidden => ("FORBIDDEN", "Forbidden".into()),
            AppError::Conflict(msg) => ("CONFLICT", msg.clone()),
            AppError::Internal => ("INTERNAL_ERROR", "Internal error".into()),
        };

        HttpResponse::build(self.status_code())
            .json(ApiResponse::<()> {
                success: false,
                data: None,
                error: Some(ApiError {
                    code: code.into(),
                    message,
                }),
            })
    }
}