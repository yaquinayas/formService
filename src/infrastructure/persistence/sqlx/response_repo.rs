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

}

