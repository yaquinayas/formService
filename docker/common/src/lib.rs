pub mod response;
pub mod error;
pub mod result;

// Re-exports (MUY importante para ergonomía)
pub use response::api_response::ApiResponse;
pub use response::api_error::ApiError;
pub use error::app_error::AppError;
pub use result::AppResult;