use actix_web::{web, App, HttpServer};
use dotenvy::dotenv;
use sqlx::{PgPool, decode};
use std::env;
use tracing_subscriber;
use std::sync::Arc;
use jsonwebtoken::DecodingKey;

mod application;
mod domain;
mod infrastructure;
mod presentation;


use application::usescases::forms::FormUseCase;
use application::usescases::responses::ResponseUseCase;
use infrastructure::persistence::sqlx::response_repo::SqlxResponseRepository;
use infrastructure::persistence::sqlx::form_repo::SqlxFormRepository;
use infrastructure::web::routes::register_routes;
use crate::infrastructure::auth::jwt::JwtRs256Validator;
use crate::application::auth::TokenValidator;


#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv().ok();

    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .init();

    let db_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let pool = PgPool::connect(&db_url).await.expect("Failed to create pool.");

    let repo = SqlxFormRepository::new(pool.clone());
    let response_repo = SqlxResponseRepository::new(pool.clone());
    let usecase = Arc::new(FormUseCase::new(repo));
    let response_usecase = Arc::new(ResponseUseCase::new(response_repo));

    let public_pem_path = env::var("JWT_PUBLIC_PEM_PATH")
        .unwrap_or_else(|_| "./keys/public.pem".to_owned());
    let public_pem = std::fs::read(&public_pem_path)
        .expect("Failed to read public key");
    
    let decoding_key = DecodingKey::from_rsa_pem(&public_pem)
        .expect("Failed to create decoding key");

    let token_validator: Arc<dyn TokenValidator> = Arc::new(
        JwtRs256Validator { decoding_key}
    );
    let port = env::var("PORT")
        .unwrap_or_else(|_| "8081".to_owned())
        .parse::<u16>()
        .map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidInput, err))?;

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(usecase.clone()))
            .app_data(web::Data::new(response_usecase.clone()))
            .app_data(web::Data::new(token_validator.clone()))
            .configure(register_routes)
    })
    .bind(("0.0.0.0", port))?
    .run()
    .await
}

