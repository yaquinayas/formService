use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;
use chrono::{DateTime, Utc};

#[derive(Debug, Serialize, Deserialize, FromRow, Clone)]
pub struct FormEntity {
    pub id:Uuid,
    pub name: String,
    pub description: Option<String>,
    pub created_by: Uuid,
    pub created_at: DateTime<Utc>,
    
}

#[derive(Debug, Serialize, Deserialize, FromRow, Clone)]
pub struct FormVersionEntity{
    pub id: Uuid,
    pub form_id: Uuid,
    pub version: i32,
    pub structure: serde_json::Value,
    pub created_at: DateTime<Utc>,
}