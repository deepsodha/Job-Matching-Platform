use crate::candidate;
use crate::job;
use actix_web::web;

pub fn configure_routes(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/jobs")
            .route("", web::get().to(job::list_jobs))
            .route("", web::post().to(job::create_job))
            .route("/{id}", web::get().to(job::get_job))
            .route("/{id}", web::put().to(job::update_job))
            .route("/{id}", web::delete().to(job::delete_job)),
    )
    .service(
        web::scope("/candidates")
            .route("", web::get().to(candidate::list_candidates))
            .route("", web::post().to(candidate::create_candidate))
            .route("/{id}", web::get().to(candidate::get_candidate))
            .route("/{id}", web::put().to(candidate::update_candidate))
            .route("/{id}", web::delete().to(candidate::delete_candidate))
            .route("/{id}/matches", web::get().to(candidate::candidate_matches)),
    );
}
