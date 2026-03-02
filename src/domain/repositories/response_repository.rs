use async_trait::async_trait;
use uuid::Uuid;
use crate::domain::response::{FormResponse, ResponseData};
use crate::domain::errors::DomainError;

#[async_trait]
pub trait ResponseRepository{
    async fn save(
        &self,
        response: FormResponse,
        data: ResponseData,
    ) -> Result<(), DomainError>;
    
    async fn find_by_form(
        &self,
        form_id: Uuid,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<(FormResponse, ResponseData)>, DomainError>;

    async fn find_by_id(
        &self,
        response_id: Uuid,
    ) -> Result<Option<(FormResponse, ResponseData)>, DomainError>;
}