use crate::candidate::{Candidate, MatchResult};
use crate::db::AppState;
use crate::error::ApiError;
use crate::job::{validate_job_request, CreateJobRequest, Job, JobRecord};
use crate::match_logic::calculate_match;
use actix_web::{web, HttpResponse, Responder};
use sqlx::types::Json;

pub async fn list_jobs(state: web::Data<AppState>) -> Result<impl Responder, ApiError> {
    let jobs = sqlx::query_as::<_, JobRecord>(
        "SELECT id, title, description, required_skills FROM jobs ORDER BY id",
    )
    .fetch_all(&state.pool)
    .await?
    .into_iter()
    .map(Job::from)
    .collect::<Vec<_>>();

    Ok(HttpResponse::Ok().json(jobs))
}

pub async fn get_job(path: web::Path<i64>, state: web::Data<AppState>) -> Result<impl Responder, ApiError> {
    let job_id = path.into_inner();
    let job = fetch_job(&state.pool, job_id).await?;

    Ok(HttpResponse::Ok().json(job))
}

pub async fn create_job(
    payload: web::Json<CreateJobRequest>,
    state: web::Data<AppState>,
) -> Result<impl Responder, ApiError> {
    validate_job_request(&payload)?;

    let result = sqlx::query(
        "INSERT INTO jobs (title, description, required_skills) VALUES (?, ?, ?)",
    )
    .bind(&payload.title)
    .bind(&payload.description)
    .bind(Json(payload.required_skills.clone()))
    .execute(&state.pool)
    .await?;

    let job_id = result.last_insert_rowid();
    let job = fetch_job(&state.pool, job_id).await?;
    Ok(HttpResponse::Created().json(job))
}

pub async fn update_job(
    path: web::Path<i64>,
    payload: web::Json<CreateJobRequest>,
    state: web::Data<AppState>,
) -> Result<impl Responder, ApiError> {
    validate_job_request(&payload)?;
    let job_id = path.into_inner();
    let rows = sqlx::query(
        "UPDATE jobs SET title = ?, description = ?, required_skills = ? WHERE id = ?",
    )
    .bind(&payload.title)
    .bind(&payload.description)
    .bind(Json(payload.required_skills.clone()))
    .bind(job_id)
    .execute(&state.pool)
    .await?;

    if rows.rows_affected() == 0 {
        return Err(ApiError::NotFound(format!("job {job_id} not found")));
    }

    let job = fetch_job(&state.pool, job_id).await?;
    Ok(HttpResponse::Ok().json(job))
}

pub async fn delete_job(path: web::Path<i64>, state: web::Data<AppState>) -> Result<impl Responder, ApiError> {
    let job_id = path.into_inner();
    let rows = sqlx::query("DELETE FROM jobs WHERE id = ?")
        .bind(job_id)
        .execute(&state.pool)
        .await?;

    if rows.rows_affected() == 0 {
        return Err(ApiError::NotFound(format!("job {job_id} not found")));
    }

    Ok(HttpResponse::NoContent().finish())
}

pub async fn candidate_matches_for_jobs(
    candidate: &Candidate,
    pool: &sqlx::SqlitePool,
    top_n: usize,
) -> Result<Vec<MatchResult>, ApiError> {
    let jobs = sqlx::query_as::<_, JobRecord>(
        "SELECT id, title, description, required_skills FROM jobs",
    )
    .fetch_all(pool)
    .await?;

    let mut matches: Vec<MatchResult> = jobs
        .into_iter()
        .map(|job| {
            let (score, shared_skills) = calculate_match(&candidate.skills, &job.required_skills);
            MatchResult {
                job_id: job.id,
                title: job.title,
                match_score: score,
                shared_skills,
            }
        })
        .collect();

    matches.sort_by(|a, b| {
        b.match_score
            .cmp(&a.match_score)
            .then_with(|| a.job_id.cmp(&b.job_id))
    });

    let mut matches = matches;
    if matches.len() > top_n {
        matches.truncate(top_n);
    }

    Ok(matches)
}

pub async fn fetch_job(pool: &sqlx::SqlitePool, job_id: i64) -> Result<Job, ApiError> {
    let job = sqlx::query_as::<_, JobRecord>(
        "SELECT id, title, description, required_skills FROM jobs WHERE id = ?",
    )
    .bind(job_id)
    .fetch_optional(pool)
    .await?;

    job.map(Job::from)
        .ok_or_else(|| ApiError::NotFound(format!("job {job_id} not found")))
}
