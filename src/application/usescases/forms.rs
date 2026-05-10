use async_trait::async_trait;
use reqwest::tls::Version;
use serde_json::Value;
use uuid::Uuid;

use crate::domain::form::{Form, FormVersion};
use crate::application::errors::AppError;
// Definición del repositorio de formulario. No se implementa como se hace
#[async_trait]
pub trait FormRepository: Send + Sync {
    async fn create_form_with_initial_version(
        &self,
        form: Form,
        structure: Value,
    ) -> Result<Form, AppError>;
    async fn create_new_version(
        &self,
        form_id: Uuid,
        structure: Value,
    ) -> Result<FormVersion, AppError>;
    async fn get_version_form(&self, form_id: Uuid, version: i32) -> Result<FormVersion, AppError>;
    async fn get_last_version_form(&self, form_id: Uuid) -> Result<FormVersion, AppError>;
    async fn get_versions_form(&self, form_id: Uuid) -> Result<Vec<FormVersion>, AppError>;
    async fn get_forms_by_user(&self, user_id: Uuid) -> Result<Vec<Form>, AppError>;
    async fn get_form_by_id(&self, form_id: Uuid) -> Result<Form, AppError>;
    async fn update_form_version(
        &self,
        form_id: Uuid, 
        version: i32, 
        structure: Value,
        name: String,
        description: Option<String>,
    ) -> Result<FormVersion, AppError>;
    async fn archive_form(&self, form_id: Uuid, state: bool) -> Result<(), AppError>;
    async fn delete_form(&self, form_id: Uuid) -> Result<(), AppError>;
    async fn delete_version(&self, version_id: Uuid) -> Result<(), AppError>;
}
//Lógica pura de casos de uso -> Aqui no se sabe como se guarda o recupera la información
pub struct FormUseCase<R: FormRepository> {
    repo: R,
}

impl<R: FormRepository> FormUseCase<R>{
    pub fn new(repo: R) -> Self {
        Self { repo }
    }
    pub async fn create_form_with_initial_version(
        &self,
        name: String,
        description: Option<String>,
        created_by: Uuid,
        structure: Value,
    ) -> Result<Form, AppError> {
        
        let form = Form {
            id: Uuid::new_v4(),
            name,
            description,
            created_by,
        };
        
        self.repo.create_form_with_initial_version(form, structure).await

        
    }
    pub async fn create_new_version(
        &self,
        form_id: Uuid,
        structure: Value,
    ) -> Result<FormVersion, AppError> {
        
        self.repo.create_new_version(form_id, structure).await
    }
    pub async fn get_version_form(&self, form_id: Uuid, version: i32) -> Result<FormVersion, AppError> {
        self.repo.get_version_form(form_id, version).await
    }
    pub async fn get_last_version_form(&self, form_id: Uuid) -> Result<FormVersion, AppError> {
        self.repo.get_last_version_form(form_id).await
    }
    pub async fn get_versions_form(&self, form_id: Uuid) -> Result<Vec<FormVersion>, AppError> {
        self.repo.get_versions_form(form_id).await
    }
    pub async fn get_forms_by_user(&self, user_id: Uuid) -> Result<Vec<Form>, AppError> {
        self.repo.get_forms_by_user(user_id).await
    }
    pub async fn get_form_by_id(&self, form_id: Uuid) -> Result<Form, AppError> {
        //tracing
        tracing::info!("Getting form by id usecase: {:?}", form_id);
        self.repo.get_form_by_id(form_id).await
    }
    pub async fn update_form_version(
        &self,
        form_id: Uuid,
        version: i32,
        structure: Value,
    ) -> Result<FormVersion, AppError> {
        let structure_form =structure.get("structure")
        .ok_or(AppError::Validation("Missing 'structure'".into()))?
        .clone();
        let name_form = structure.get("name")
        .ok_or(AppError::Validation("Missing 'name'".into()))?
        .as_str()
        .map(String::from)
        .unwrap_or_else(|| "Untitled Form".to_string());
        let desc_form = structure.get("description")
        .ok_or(AppError::Validation("Missing 'description'".into()))?
        .as_str()
        .map(String::from);
    
        self.repo.update_form_version(form_id, version, structure_form, name_form, desc_form).await
    }
    pub async fn archive_form(&self, form_id: Uuid, state: bool) -> Result<(), AppError> {
        self.repo.archive_form(form_id, state).await
    }
    pub async fn delete_form(&self, form_id: Uuid) -> Result<(), AppError> {
        self.repo.delete_form(form_id).await
    }
    pub async fn delete_version(&self, version_id: Uuid) -> Result<(), AppError> {
        self.repo.delete_version(version_id).await
    }
    
}