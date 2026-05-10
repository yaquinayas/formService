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
    async fn get_responses(&self) -> Result<Vec<FormResponse>, AppError>;
    async fn get_responses_by_user(&self, user_id: Uuid) -> Result<Vec<FormResponse>, AppError>;
    async fn get_response_by_id(&self, response_id: Uuid) -> Result<FormResponse, AppError>;
    async fn get_response_data_by_id(&self, response_id: Uuid) -> Result<ResponseData, AppError>;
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
        _metadata: Option<Value>,
    ) -> Result<(), AppError> {
        let response = FormResponse {
            id: Uuid::new_v4(),
            form_id,
            form_version_id,
            user_id: Some(user_id),
            submitted_at: Utc::now(),
            metadata: _metadata.unwrap_or_else(|| json!({})), // metadata
        };
        let response_data = ResponseData {
            id: Uuid::new_v4(),
            response_id: response.id,
            data,
        };
        self.repo.submit_response(response, response_data).await
    }

    pub async fn get_responses(&self) -> Result<Vec<FormResponse>, AppError> {
        // Aquí podrías implementar la lógica para obtener las respuestas, por ejemplo, llamando a un método del repositorio
        // return self.repo.get_responses().await;
        self.repo.get_responses().await
    }

    pub async fn get_responses_by_user(&self, user_id: Uuid) -> Result<Vec<FormResponse>, AppError> {
        self.repo.get_responses_by_user(user_id).await
    }

    pub async fn get_response_by_id(&self, response_id: Uuid) -> Result<FormResponse, AppError> {
        self.repo.get_response_by_id(response_id).await
    }
    pub async fn get_response_data_by_id(&self, response_id: Uuid) -> Result<ResponseData, AppError> {
        self.repo.get_response_data_by_id(response_id).await
    }
}

