use actix_web::{http::StatusCode, test, App};
use job_matching_platform::{
    candidate::{Candidate, CreateCandidateRequest, MatchResult},
    db::AppState,
    job::CreateJobRequest,
    routes::configure_routes,
};

#[actix_web::test]
async fn candidate_create_read_update_delete() {
    let pool = super::common::test_pool().await;
    let app = test::init_service(
        App::new()
            .app_data(actix_web::web::Data::new(AppState::new(pool.clone())))
            .configure(configure_routes),
    )
    .await;

    let payload = CreateCandidateRequest {
        name: "Dana".into(),
        skills: vec!["rust".into(), "tokio".into()],
    };

    let created: Candidate = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/candidates")
            .set_json(&payload)
            .to_request(),
    )
    .await;
    assert_eq!(created.name, payload.name);

    let fetched: Candidate = test::call_and_read_body_json(
        &app,
        test::TestRequest::get()
            .uri(&format!("/candidates/{}", created.id))
            .to_request(),
    )
    .await;
    assert_eq!(fetched.id, created.id);

    let update_payload = CreateCandidateRequest {
        name: "Dana Updated".into(),
        skills: vec!["rust".into(), "sql".into()],
    };
    let updated: Candidate = test::call_and_read_body_json(
        &app,
        test::TestRequest::put()
            .uri(&format!("/candidates/{}", created.id))
            .set_json(&update_payload)
            .to_request(),
    )
    .await;
    assert_eq!(updated.name, "Dana Updated");
    assert_eq!(updated.skills.len(), 2);

    let delete_res = test::call_service(
        &app,
        test::TestRequest::delete()
            .uri(&format!("/candidates/{}", created.id))
            .to_request(),
    )
    .await;
    assert_eq!(delete_res.status(), StatusCode::NO_CONTENT);

    let get_res = test::call_service(
        &app,
        test::TestRequest::get()
            .uri(&format!("/candidates/{}", created.id))
            .to_request(),
    )
    .await;
    assert_eq!(get_res.status(), StatusCode::NOT_FOUND);
}

#[actix_web::test]
async fn candidate_match_endpoint_respects_top_n() {
    let pool = super::common::test_pool().await;
    let app = test::init_service(
        App::new()
            .app_data(actix_web::web::Data::new(AppState::new(pool.clone())))
            .configure(configure_routes),
    )
    .await;

    let candidate_payload = CreateCandidateRequest {
        name: "Taylor".into(),
        skills: vec!["rust".into(), "sql".into(), "tokio".into()],
    };
    let candidate: Candidate = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/candidates")
            .set_json(&candidate_payload)
            .to_request(),
    )
    .await;

    let jobs = vec![
        CreateJobRequest {
            title: "Rust + SQL".into(),
            description: None,
            required_skills: vec!["rust".into(), "sql".into()],
        },
        CreateJobRequest {
            title: "Rust Only".into(),
            description: None,
            required_skills: vec!["rust".into()],
        },
        CreateJobRequest {
            title: "Tokio Only".into(),
            description: None,
            required_skills: vec!["tokio".into()],
        },
    ];

    for job in jobs {
        let _created: job_matching_platform::job::Job = test::call_and_read_body_json(
            &app,
            test::TestRequest::post().uri("/jobs").set_json(&job).to_request(),
        )
        .await;
    }

    let res: Vec<MatchResult> = test::call_and_read_body_json(
        &app,
        test::TestRequest::get()
            .uri(&format!("/candidates/{}/matches?top_n=2", candidate.id))
            .to_request(),
    )
    .await;

    assert_eq!(res.len(), 2);
    assert!(res[0].match_score >= res[1].match_score);
    assert_eq!(res[0].title, "Rust + SQL");
}
