use actix_web::{web, HttpResponse};

use super::handlers::forms::{new_form, new_version_form,
     version_form, last_version_form, versions_form, list_forms_user, form_by_id, 
     update_form_version, archive_form,
     delete_form, delete_version};
     
use super::handlers::responses::{
    submit_response,
    get_responses,
    responses_by_user,
    response_by_id,
    response_data_by_id,
    //list_responses_by_form,
    //get_response_by_id,
};

pub fn register_routes(cfg: &mut web::ServiceConfig) {
    cfg.route("/health", web::get().to(|| async {
        HttpResponse::Ok().json(serde_json::json!({ "status": "ok" }))
    }));
    cfg.service(
        web::scope("/forms")
            .route("/{form_id}/versions/{version_id}/saveresponse", web::post().to(submit_response))
            
            .route("", web::post().to(new_form))//tested
            .route("/{form_id}/versions", web::post().to(new_version_form))//tested
            //validar este escenario porque llega info adicional a la version..
            .route("/{form_id}/version/{version}", web::get().to(version_form))//tested
            .route("/{form_id}/last_version", web::get().to(last_version_form))//tested
            .route("/{form_id}/versions", web::get().to(versions_form))//tested
            .route("/{user_id}/user", web::get().to(list_forms_user))
            .route("/{form_id}/id", web::get().to(form_by_id))//tested


            .route("/{form_id}/update/{version}", web::put().to(update_form_version))//tested
            
            .route("/{form_id}/archive", web::put().to(archive_form))//tested
            
            .route("/{form_id}/delete", web::delete().to(delete_form))//tested
            // delete de version de form
            .route("/{version}/deleteversion", web::delete().to(delete_version))//tested

            //rutas respuestas //implementar paginación? ---------- !todo
            .route("/getresponses", web::get().to(get_responses) )
            .route("/responsesByUser/{user_id}",web::get().to(responses_by_user))
            .route("/responseById/{response_id}",web::get().to(response_by_id))
            //ruta para obtener la data de la respuesta, no solo el metadata
            .route("/responseData/{response_id}",web::get().to(response_data_by_id))
    );
}
