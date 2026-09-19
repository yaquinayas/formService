use serde::Serialize;

#[derive(Serialize)]
pub struct ApiError {
    pub code: String,
    pub message: String,
}