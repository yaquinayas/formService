use thiserror::Error;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("Database error:")]
    Database(#[from] sqlx::Error),
    #[error("Form already exists")]
    FormAlreadyExists,
    #[error("Unexpected error")]
    Unexpected,
    #[error("Validation error: {0}")]
    Validation(String),
}