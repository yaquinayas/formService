use sqlx::PgPool;
use uuid::Uuid;
use serde_json::Value;

use crate::application::usescases::responses::ResponseRepository;
use crate::domain::response::{FormResponse, ResponseData};
use crate::application::errors::AppError;

pub struct SqlxResponseRepository {
    pub pool: PgPool,
}

impl SqlxResponseRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl ResponseRepository for SqlxResponseRepository {
    async fn submit_response(
        &self,
        response: FormResponse,
        data: ResponseData,

    ) -> Result<(), AppError> {
        let mut tx = self.pool.begin().await?;
        
        sqlx::query!(
            "INSERT INTO forms_responses (id, form_id, form_version_id, user_id, submitted_at, metadata) VALUES ($1, $2, $3, $4, $5, $6)",
            response.id,
            response.form_id,
            response.form_version_id,
            response.user_id,
            response.submitted_at,
            response.metadata
        )
        .execute(&mut *tx)
        .await?;
        
        sqlx::query!(
            "INSERT INTO form_response_data (id, response_id, data) VALUES ($1, $2, $3)",
            data.id,
            data.response_id,
            data.data
        )
        .execute(&mut *tx)
        .await?;
        
        tx.commit().await?;
        
        Ok(())
    }

    async fn get_responses(&self) -> Result<Vec<FormResponse>, AppError> {
        let responses = sqlx::query_as!(
            FormResponse,
            "SELECT id, form_id, form_version_id, user_id, submitted_at, metadata FROM forms_responses"
        )
        .fetch_all(&self.pool)
        .await?;
        
        Ok(responses)
    }

    async fn get_responses_by_user(&self, user_id: Uuid) -> Result<Vec<FormResponse>, AppError> {
        let responses = sqlx::query_as!(
            FormResponse,
            "SELECT id, form_id, form_version_id, user_id, submitted_at, metadata FROM forms_responses WHERE user_id = $1",
            user_id
        )
        .fetch_all(&self.pool)
        .await?;
        
        Ok(responses)
    }

    async fn get_response_by_id(&self, response_id: Uuid) -> Result<FormResponse, AppError> {
        let response = sqlx::query_as!(
            FormResponse,
            "SELECT id, form_id, form_version_id, user_id, submitted_at, metadata FROM forms_responses WHERE id = $1",
            response_id
        )
        .fetch_one(&self.pool)
        .await?;
        
        Ok(response)
    }

    async fn get_response_data_by_id(&self, response_id: Uuid) -> Result<ResponseData, AppError> {
        let response = sqlx::query_as!(
            ResponseData,
            "SELECT id, response_id, data FROM form_response_data WHERE response_id = $1",
            response_id
        )
        .fetch_one(&self.pool)
        .await?;
        
        Ok(response)
    }

}

