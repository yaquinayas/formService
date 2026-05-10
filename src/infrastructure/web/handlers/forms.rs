use actix_web::web::Payload;
use actix_web::{web, HttpResponse};
use common::ApiResponse;
use uuid::Uuid;
use std::sync::Arc;

use crate::application::usescases::forms::FormUseCase;
use crate::infrastructure::persistence::sqlx::form_repo::SqlxFormRepository;
use crate::presentation::middleware::auth::AuthExtractor;
// handler no contiene lógica, sólo traduce HTTP en UseCase

pub async fn new_form(
    AuthExtractor(user): AuthExtractor,
    payload: web::Json<serde_json::Value>,
    usecase: web::Data<Arc<FormUseCase<SqlxFormRepository>>>,
) -> HttpResponse {
    let req = payload.into_inner();
    match usecase
        .create_form_with_initial_version(
            req.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string(),
            req.get("description").and_then(|v| v.as_str()).map(|s| s.to_string()),
            user.user_id,
            req.get("structure").cloned().unwrap_or(serde_json::json!({})),
        )
        .await
    {
        Ok(form) => HttpResponse::Ok().json(form),
        Err(e) => {
            tracing::error!("Error creating form: {:?}", e);
            HttpResponse::InternalServerError().finish()
        }
    }
}


pub async fn new_version_form(
    AuthExtractor(_user): AuthExtractor,
    path: web::Path<Uuid>,
    payload: web::Json<serde_json::Value>,
    usecase: web::Data<Arc<FormUseCase<SqlxFormRepository>>>,
) -> HttpResponse {
    let form_id = path.into_inner();
    let structure = payload.into_inner();

    match usecase
        .create_new_version(form_id, structure)
        .await 
    {
        Ok(version) => HttpResponse::Ok().json(version),
        Err(e) => {
            tracing::error!("Error creating form version: {:?}", e);
            HttpResponse::InternalServerError().finish()
        }
        
    }
}

pub async fn version_form(
    AuthExtractor(_user): AuthExtractor,
    path: web::Path<(Uuid, i32)>,
    usecase: web::Data<Arc<FormUseCase<SqlxFormRepository>>>,
) -> HttpResponse {
    let (form_id, version) = path.into_inner();

    match usecase.get_version_form(form_id, version).await {
        Ok(version) => HttpResponse::Ok().json(version),
        Err(e) => {
            tracing::error!("Error getting form version: {:?}", e);
            HttpResponse::InternalServerError().finish()
        }
    }
}

pub async fn last_version_form(
    AuthExtractor(_user): AuthExtractor,
    path: web::Path<Uuid>,
    usecase: web::Data<Arc<FormUseCase<SqlxFormRepository>>>,
) -> HttpResponse {
    let form_id = path.into_inner();

    match usecase.get_last_version_form(form_id).await {
        Ok(version) => HttpResponse::Ok().json(version),
        Err(e) => {
            tracing::error!("Error getting last form version: {:?}", e);
            HttpResponse::InternalServerError().finish()
        }
    }
}

pub async fn versions_form(
    AuthExtractor(_user): AuthExtractor,
    path: web::Path<Uuid>,
    usecase: web::Data<Arc<FormUseCase<SqlxFormRepository>>,>,
) -> HttpResponse {
    let form_id = path.into_inner();
    match usecase.get_versions_form(form_id).await {
        Ok(versions) => HttpResponse::Ok().json(versions),
        Err(e) => {
            tracing::error!("Error getting form versions: {:?}", e);
            HttpResponse::InternalServerError().finish()
        }
    }
}

pub async fn list_forms_user(
    AuthExtractor(user): AuthExtractor,
    usecase: web::Data<Arc<FormUseCase<SqlxFormRepository>>>,
) -> HttpResponse {
    match usecase.get_forms_by_user(user.user_id).await{
        Ok(forms) => HttpResponse::Ok().json(forms),
        Err(e) =>{
            tracing::error!("Error listing forms: {:?}", e);
            HttpResponse::InternalServerError().finish()
        }
    }
}

pub async fn form_by_id(
    AuthExtractor(_user): AuthExtractor,
    path: web::Path<Uuid>,
    usecase: web::Data<Arc<FormUseCase<SqlxFormRepository>>>,
) -> HttpResponse {
    let form_id = path.into_inner();
    //mensaje debug error
    tracing::info!("Getting form by id: {:?}", form_id);
    match usecase.get_form_by_id(form_id).await {
        Ok(form) => HttpResponse::Ok().json(form),
        Err(e) => {
            tracing::error!("Error getting form by id: {:?}", e);
            HttpResponse::InternalServerError().finish()
        }
    }
}

pub async fn update_form_version(
    AuthExtractor(_user): AuthExtractor,
    path: web::Path<(Uuid, i32)>,
    payload: web::Json<serde_json::Value>,
    usecase: web::Data<Arc<FormUseCase<SqlxFormRepository>>>,
) -> HttpResponse {
    let (form_id, version) = path.into_inner();
    
    let structure = payload.into_inner();
    
    match usecase.update_form_version(form_id, version ,structure).await {
        Ok(version) => HttpResponse::Ok().json(version),
        Err(e) => {
            tracing::error!("Error updating form version: {:?}", e);
            HttpResponse::InternalServerError().finish()
        }
    }
}

pub async fn archive_form(
    AuthExtractor(_user): AuthExtractor,
    path: web::Path<Uuid>,
    payload: web::Json<serde_json::Value>,
    usecase: web::Data<Arc<FormUseCase<SqlxFormRepository>>>,
) -> HttpResponse {
    let form_id = path.into_inner();
    let state_form = payload.into_inner().get("archived")
        .and_then(|v| v.as_bool())
        .unwrap_or(true);
    tracing::info!("Archiving form with id: {:?}, state: {:?}", form_id, state_form);

    match usecase.archive_form(form_id, state_form).await {
        Ok(value) => HttpResponse::Ok().json(ApiResponse {
            success: true,
            data: Some(value),
            error: None,
        }),
        Err(e) => {
            tracing::error!("Error archiving form: {:?}", e);
            HttpResponse::InternalServerError().finish()
        }
    }
}

pub async fn delete_form(
    AuthExtractor(_user): AuthExtractor,
    path: web::Path<Uuid>,
    usecase: web::Data<Arc<FormUseCase<SqlxFormRepository>>>,
) -> HttpResponse {
    let form_id = path.into_inner();

    match usecase.delete_form(form_id).await {
        Ok(value) => HttpResponse::Ok().json(ApiResponse{
            success:true,
            data: Some(value),
            error:None
        }),
        Err(e) => {
            tracing::error!("Error deleting form: {:?}", e);
            HttpResponse::InternalServerError().finish()
        }
    }
}

pub async fn delete_version(
    AuthExtractor(_user): AuthExtractor,
    path: web::Path<Uuid>,
    usecase: web::Data<Arc<FormUseCase<SqlxFormRepository>>>,
) -> HttpResponse {
    let version_id = path.into_inner();

    match usecase.delete_version(version_id).await {
        Ok(value) => HttpResponse::Ok().json(ApiResponse{
            success:true,
            data: Some(value),
            error:None
        }),
        Err(e) => {
            tracing::error!("Error deleting version: {:?}", e);
            HttpResponse::InternalServerError().finish()
        }
    }
}
