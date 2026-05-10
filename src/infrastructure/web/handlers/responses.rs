use actix_web::dev::AppService;
use actix_web::{post, web, HttpResponse, HttpRequest};
use reqwest::Response;
use uuid::Uuid;
use std::path;
use std::sync::Arc;
use common::{ApiResponse};

use crate::application::usescases::responses::ResponseUseCase;
use crate::domain::form;
use crate::infrastructure::persistence::sqlx::response_repo::SqlxResponseRepository;
use crate::presentation::middleware::auth::AuthExtractor;



pub async fn submit_response(
    AuthExtractor(_user): AuthExtractor,
    path: web::Path<(Uuid, Uuid)>, // (form_id, version_id)
    payload : web::Json<serde_json::Value>,
    usecase: web::Data<Arc<ResponseUseCase<SqlxResponseRepository>>>,
) -> HttpResponse {
    //escribir en consola si llega aqui
        tracing::info!("Received submit_response request with payload: {:?}", payload);
    //Obtener info de usuario de authextractor
    let user_id = _user.user_id; // Aquí deberías extraer el user_id del AuthExtractor en lugar de generar uno nuevo
    let (form_id, version_id) = path.into_inner();

    let req = payload.into_inner();
    match usecase
        .submit_response(
            form_id,
            version_id,
            user_id,
            req.get("data").cloned().unwrap_or(serde_json::json!({})),
            req.get("metadata").cloned(),
           // None, // Aquí podrías extraer la IP del cliente si es necesario
           // None, // Aquí podrías extraer el User-Agent del cliente si es necesario
           

        )
        .await
    {
    Ok(value) => {HttpResponse::Ok().json(ApiResponse {
        success: true,
        data: Some(value),
        error: None,})
    }
    Err(e) => {
            tracing::error!("Error submitting response: {:?}", e);
            HttpResponse::InternalServerError().finish()
        }
    }
}
pub async fn get_responses(
    AuthExtractor(_user): AuthExtractor,
    usecase: web::Data<Arc<ResponseUseCase<SqlxResponseRepository>>>,
) -> HttpResponse {
    
    match usecase.get_responses().await {
        Ok(responses) => HttpResponse::Ok().json(ApiResponse {
            success: true,
            data: Some(responses),
            error: None,
        }),
        Err(e) => {
            tracing::error!("Error fetching responses: {:?}", e);
            HttpResponse::InternalServerError().finish()
        }
    }
}

pub async fn responses_by_user(
    AuthExtractor(_user): AuthExtractor,
    path: web::Path<Uuid>,
    usecase: web::Data<Arc<ResponseUseCase<SqlxResponseRepository>>>,
) -> HttpResponse {
    let user_id = path.into_inner();
    match usecase.get_responses_by_user(user_id).await {
        Ok(responses) => HttpResponse::Ok().json(ApiResponse {
            success: true,
            data: Some(responses),
            error: None,
        }),
        Err(e) => {
            tracing::error!("Error fetching responses by user: {:?}", e);
            HttpResponse::InternalServerError().finish()
        }
    }
}

pub async fn response_by_id(
    AuthExtractor(_user): AuthExtractor,
    path: web::Path<Uuid>,
    usecase: web::Data<Arc<ResponseUseCase<SqlxResponseRepository>>>,
) -> HttpResponse {
    let response_id = path.into_inner();
    match usecase.get_response_by_id(response_id).await {
        Ok(response) => HttpResponse::Ok().json(ApiResponse {
            success: true,
            data: Some(response),
            error: None,
        }),
        Err(e) => {
            tracing::error!("Error fetching response by id: {:?}", e);
            HttpResponse::InternalServerError().finish()
        }
    }
}

pub async fn response_data_by_id(
    AuthExtractor(_user): AuthExtractor,
    path: web::Path<Uuid>,
    usecase: web::Data<Arc<ResponseUseCase<SqlxResponseRepository>>>,
) -> HttpResponse {
    let response_id = path.into_inner();
    match usecase.get_response_data_by_id(response_id).await {
        Ok(response) => HttpResponse::Ok().json(ApiResponse {
            success: true,
            data: Some(response),
            error: None,
        }),
        Err(e) => {
            tracing::error!("Error fetching response data by id: {:?}", e);
            HttpResponse::InternalServerError().finish()
        }
    }
}