use actix_web::{post, web, HttpResponse, HttpRequest};
use uuid::Uuid;
use serde::Deserialize;
use serde_json::Value;

use crate::application::usescases::responses::SubmitResponseUseCase;
use crate::infrastructure::persistence::sqlx::response_repo::PgResponseRepository;

#[derive(Deserialize)]
pub struct SubmitResponsePayload {
    pub data: Value,
    pub metadata: Option<Value>,
}

pub async fn submit_response(
    pool: web::Data<sqlx::PgPool>,
    path: web::Path<(Uuid, Uuid)>,
    payload: web::Json<SubmitResponsePayload>,
    req: HttpRequest,
) -> HttpResponse {
    let (form_id, version_id) = path.into_inner();

    let repo = PgResponseRepository {
        pool: pool.get_ref().clone(),
    };

    let usecase = SubmitResponseUseCase { repo };

    let result = usecase.execute(
        form_id,
        version_id,
        None, // Aquí podrías extraer el user_id de la sesión o token si es necesario
        payload.data.clone(),
        payload.metadata.clone(),
        req.connection_info().realip_remote_addr().map(String::from),
        req.headers()
            .get("User-Agent")
            .and_then(|h| h.to_str().ok())
            .map(String::from),
    ).await;

    match result {
        Ok(id) => HttpResponse::Created().json(id),
        Err(_) => HttpResponse::InternalServerError().finish(),
        
    }

}