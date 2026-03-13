use actix_web::web;

use super::handlers::forms::{new_form, new_version_form,
     version_form, last_version_form, versions_form, list_forms_user, form_by_id, 
     update_form_version, archive_form,
     delete_form};
     
use super::handlers::responses::{
    submit_response
    //list_responses_by_form,
    //get_response_by_id,
};

pub fn register_routes(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/forms")
            .route("/{form_id}/versions/{version_id}/responses1", web::post().to(submit_response))
            
            .route("", web::post().to(new_form))//tested
            .route("/{form_id}/versions", web::post().to(new_version_form))//tested
            
            .route("/{form_id}/version/{version}", web::get().to(version_form))//tested
            .route("/{form_id}/last_version", web::get().to(last_version_form))//tested
            .route("/{form_id}/versions", web::get().to(versions_form))//tested
            .route("/{user_id}/user", web::get().to(list_forms_user))
            .route("/{form_id}/id", web::get().to(form_by_id))//tested


            .route("/{form_id}/update/{version}", web::put().to(update_form_version))
            .route("/{form_id}/archive", web::post().to(archive_form))
            
            .route("/{form_id}/delete", web::delete().to(delete_form))

            //rutas respuestas
            .route("/{form_id}/versions/{version_id}/responses2", web::get().to(submit_response) )
           /* .route(
                "/{form_id}/responses",
                web::get().to(list_responses_by_form)
            )
            .route(
                "/{form_id}/responses/{response_id}",
                web::get().to(get_response_by_id)
            ) */
    );
}