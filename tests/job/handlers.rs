use actix_web::{http::StatusCode, test, App};
use job_matching_platform::{
    db::AppState,
    job::{CreateJobRequest, Job},
    routes::configure_routes,
};

#[actix_web::test]
async fn job_create_read_update_delete() {
    let pool = super::common::test_pool().await;
    let app = test::init_service(
        App::new()
            .app_data(actix_web::web::Data::new(AppState::new(pool.clone())))
            .configure(configure_routes),
    )
    .await;

    let payload = CreateJobRequest {
        title: "Backend Engineer".into(),
        description: Some("Work on APIs".into()),
        required_skills: vec!["rust".into(), "sql".into()],
    };

    // Create
    let created: Job = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/jobs")
            .set_json(&payload)
            .to_request(),
    )
    .await;
    assert_eq!(created.title, payload.title);

    // Read
    let fetched: Job = test::call_and_read_body_json(
        &app,
        test::TestRequest::get()
            .uri(&format!("/jobs/{}", created.id))
            .to_request(),
    )
    .await;
    assert_eq!(fetched.id, created.id);

    // Update
    let update_payload = CreateJobRequest {
        title: "Senior Backend Engineer".into(),
        description: Some("Own APIs".into()),
        required_skills: vec!["rust".into(), "sql".into(), "tokio".into()],
    };
    let updated: Job = test::call_and_read_body_json(
        &app,
        test::TestRequest::put()
            .uri(&format!("/jobs/{}", created.id))
            .set_json(&update_payload)
            .to_request(),
    )
    .await;
    assert_eq!(updated.title, "Senior Backend Engineer");
    assert_eq!(updated.required_skills.len(), 3);

    // Delete
    let delete_res = test::call_service(
        &app,
        test::TestRequest::delete()
            .uri(&format!("/jobs/{}", created.id))
            .to_request(),
    )
    .await;
    assert_eq!(delete_res.status(), StatusCode::NO_CONTENT);

    let get_res = test::call_service(
        &app,
        test::TestRequest::get()
            .uri(&format!("/jobs/{}", created.id))
            .to_request(),
    )
    .await;
    assert_eq!(get_res.status(), StatusCode::NOT_FOUND);
}
