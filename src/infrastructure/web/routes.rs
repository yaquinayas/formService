use actix_web::web;

use super::handlers::forms::{create_form_version, list_forms};

pub fn register_routes(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/forms")
            .route("", web::get().to(list_forms))
            .route("/{id}/versions", web::post().to(create_form_version)),
    );
}