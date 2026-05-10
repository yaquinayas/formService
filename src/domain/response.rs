use uuid::Uuid;
use chrono::{DateTime, Utc};
use serde_json::Value;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FormResponse {
    pub id: Uuid,
    pub form_id: Uuid,
    pub form_version_id: Uuid,
    pub user_id: Option<Uuid>,
    pub submitted_at: DateTime<Utc>,
    pub metadata: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResponseData{
    pub id: Uuid,
    pub response_id: Uuid,
    pub data: Value,
}