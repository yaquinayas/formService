use async_trait::async_trait;
use reqwest::tls::Version;
use serde_json::Value;
use uuid::Uuid;

use crate::domain::form::{Form, FormVersion};
// Definición del repositorio de formulario. No se implementa como se hace
#[async_trait]
pub trait FormRepository: Send + Sync {
    async fn list_by_user(&self, user_id: Uuid) -> anyhow::Result<Vec<Form>>;
    async fn get_last_version(&self, form_id: Uuid) -> anyhow::Result<Option<i32>>;
    async fn insert_version(
        &self,
        form_id: Uuid,
        version: i32,
        structure: Value,
    ) -> anyhow::Result<FormVersion>;
}
//Lógica pura de casos de uso -> Aqui no se sabe como se guarda o recupera la información
pub struct FormUseCase<R: FormRepository> {
    repo: R,
}

impl<R: FormRepository> FormUseCase<R>{
    pub fn new(repo: R) -> Self {
        Self { repo }
    }
    pub  async fn list_forms_by_user(&self, user_id: Uuid) -> anyhow::Result<Vec<Form>> {
        self.repo.list_by_user(user_id).await
    }

    pub async fn create_form_version(
        &self,
        form_id: Uuid,
        structure: Value,
    ) -> anyhow::Result<FormVersion> {
        let last = self.repo.get_last_version(form_id).await?;
        let version = last.unwrap_or(0) + 1;
        
        self.repo.insert_version(form_id, version, structure).await
    }
}