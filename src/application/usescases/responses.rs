use async_trait::async_trait;
use uuid::Uuid;
use chrono::Utc;
use serde_json::{Value, json};

use crate::domain::response::{self, FormResponse, ResponseData};
use crate::application::errors::AppError;
#[async_trait]
pub trait ResponseRepository: Send + Sync{
    async fn submit_response(
        &self,
        response: FormResponse,
        data: ResponseData,
    ) -> Result<(), AppError>;

}

pub struct ResponseUseCase<R: ResponseRepository> {
    repo: R,
}

impl <R: ResponseRepository> ResponseUseCase<R> {
    pub fn new(repo: R) -> Self {
        Self { repo}
    }
    pub async fn submit_response(
        &self,
        form_id: Uuid,
        form_version_id: Uuid,
        user_id: Uuid,
        data: Value,
        metadata: Option<Value>,
    ) -> Result<(), AppError> {
        let response = FormResponse {
            id: Uuid::new_v4(),
            form_id,
            form_version_id,
            user_id: Some(user_id),
            submitted_at: Utc::now(),
            metadata: json!({}), // Aquí podrías agregar cualquier metadata adicional que necesites
        };
        let response_data = ResponseData {
            id: Uuid::new_v4(),
            response_id: response.id,
            data,
        };
        self.repo.submit_response(response, response_data).await
    }

}
