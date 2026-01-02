use sqlx::PgPool;
use uuid::Uuid;
use serde_json::Value;

use crate::application::usescases::forms::FormRepository;
use crate::domain::form::{Form, FormVersion};

pub struct SqlxFormRepository {
    pool: PgPool,
}

impl SqlxFormRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl FormRepository for SqlxFormRepository {
    async fn list_by_user(&self, user_id: Uuid) -> anyhow::Result<Vec<Form>> {
        let rows = sqlx::query_as!(
            Form,
            r#"SELECT id, name, description, created_by FROM forms WHERE created_by = $1"#,
            user_id
        )
        .fetch_all(&self.pool)
        .await?;
        
        Ok(rows)
    }

    async fn get_last_version(&self, form_id: Uuid) -> anyhow::Result<Option<i32>> {
        let v = sqlx::query_scalar!(
            r#"SELECT MAX(version) FROM form_versions WHERE form_id = $1"#,
            form_id
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(v)
    }

    async fn insert_version(
        &self,
        form_id: Uuid,
        version: i32,
        structure: Value,
    ) -> anyhow::Result<FormVersion> {
        let row = sqlx::query_as!(
            FormVersion,
            r#"INSERT INTO form_versions (form_id, version, structure) 
               VALUES ($1, $2, $3) 
               RETURNING id, form_id, version, structure"#,
            form_id,
            version,
            structure
        )
        .fetch_one(&self.pool)
        .await?;
        
        Ok(row)
    }
}