use actix_web::{web, HttpResponse};
use uuid::Uuid;
use std::sync::Arc;

use crate::application::usescases::forms::FormUseCase;
use crate::infrastructure::persistence::sqlx::form_repo::SqlxFormRepository;
use crate::presentation::middleware::auth::AuthExtractor;
// handler no contiene lógica, sólo traduce HTTP en UseCase
pub async fn list_forms(
    AuthExtractor(user): AuthExtractor,
    usecase: web::Data<Arc<FormUseCase<SqlxFormRepository>>>,
) -> HttpResponse {
    match usecase.list_forms_by_user(user.user_id).await{
        Ok(forms) => HttpResponse::Ok().json(forms),
        Err(e) =>{
            tracing::error!("Error listing forms: {:?}", e);
            HttpResponse::InternalServerError().finish()
        }
    }
}

pub async fn create_form_version(
    AuthExtractor(_user): AuthExtractor,
    path: web::Path<Uuid>,
    payload: web::Json<serde_json::Value>,
    usecase: web::Data<Arc<FormUseCase<SqlxFormRepository>>>,
) -> HttpResponse {
    let form_id = path.into_inner();
    let structure = payload.into_inner();

    match usecase
        .create_form_version(form_id, structure)
        .await 
    {
        Ok(version) => HttpResponse::Ok().json(version),
        Err(e) => {
            tracing::error!("Error creating form version: {:?}", e);
            HttpResponse::InternalServerError().finish()
        }
        
    }
}