use serde::{Serialize, Deserialize};
use uuid::Uuid;
use serde_json::Value;

/// Entidad de dominio: representación lógica del formulario.
/// No depende de SQLx ni de tipos específicos de la base de datos.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Form {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub created_by: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FormVersion {
    pub id: Uuid,
    pub form_id: Uuid,
    pub version: i32,
    pub structure: Value,
}