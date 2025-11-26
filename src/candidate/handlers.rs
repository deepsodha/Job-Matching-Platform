use crate::candidate::{validate_candidate_request, Candidate, CandidateRecord, CreateCandidateRequest};
use crate::db::AppState;
use crate::error::ApiError;
use crate::job::candidate_matches_for_jobs;
use actix_web::{web, HttpResponse, Responder};
use sqlx::types::Json;

#[derive(Debug, serde::Deserialize)]
pub struct MatchQuery {
    pub top_n: Option<usize>,
}

pub async fn list_candidates(state: web::Data<AppState>) -> Result<impl Responder, ApiError> {
    let candidates = sqlx::query_as::<_, CandidateRecord>(
        "SELECT id, name, skills FROM candidates ORDER BY id",
    )
    .fetch_all(&state.pool)
    .await?
    .into_iter()
    .map(Candidate::from)
    .collect::<Vec<_>>();

    Ok(HttpResponse::Ok().json(candidates))
}

pub async fn get_candidate(
    path: web::Path<i64>,
    state: web::Data<AppState>,
) -> Result<impl Responder, ApiError> {
    let candidate_id = path.into_inner();
    let candidate = fetch_candidate(&state.pool, candidate_id).await?;
    Ok(HttpResponse::Ok().json(candidate))
}

pub async fn create_candidate(
    payload: web::Json<CreateCandidateRequest>,
    state: web::Data<AppState>,
) -> Result<impl Responder, ApiError> {
    validate_candidate_request(&payload)?;

    let result =
        sqlx::query("INSERT INTO candidates (name, skills) VALUES (?, ?)")
            .bind(&payload.name)
            .bind(Json(payload.skills.clone()))
            .execute(&state.pool)
            .await?;

    let candidate_id = result.last_insert_rowid();
    let candidate = fetch_candidate(&state.pool, candidate_id).await?;
    Ok(HttpResponse::Created().json(candidate))
}

pub async fn update_candidate(
    path: web::Path<i64>,
    payload: web::Json<CreateCandidateRequest>,
    state: web::Data<AppState>,
) -> Result<impl Responder, ApiError> {
    validate_candidate_request(&payload)?;
    let candidate_id = path.into_inner();

    let rows = sqlx::query("UPDATE candidates SET name = ?, skills = ? WHERE id = ?")
        .bind(&payload.name)
        .bind(Json(payload.skills.clone()))
        .bind(candidate_id)
        .execute(&state.pool)
        .await?;

    if rows.rows_affected() == 0 {
        return Err(ApiError::NotFound(format!(
            "candidate {candidate_id} not found"
        )));
    }

    let candidate = fetch_candidate(&state.pool, candidate_id).await?;
    Ok(HttpResponse::Ok().json(candidate))
}

pub async fn delete_candidate(
    path: web::Path<i64>,
    state: web::Data<AppState>,
) -> Result<impl Responder, ApiError> {
    let candidate_id = path.into_inner();
    let rows = sqlx::query("DELETE FROM candidates WHERE id = ?")
        .bind(candidate_id)
        .execute(&state.pool)
        .await?;

    if rows.rows_affected() == 0 {
        return Err(ApiError::NotFound(format!(
            "candidate {candidate_id} not found"
        )));
    }

    Ok(HttpResponse::NoContent().finish())
}

pub async fn candidate_matches(
    path: web::Path<i64>,
    query: web::Query<MatchQuery>,
    state: web::Data<AppState>,
) -> Result<impl Responder, ApiError> {
    let candidate_id = path.into_inner();
    let candidate = fetch_candidate(&state.pool, candidate_id).await?;

    let matches =
        candidate_matches_for_jobs(&candidate, &state.pool, query.top_n.unwrap_or(5)).await?;

    Ok(HttpResponse::Ok().json(matches))
}

pub async fn fetch_candidate(pool: &sqlx::SqlitePool, candidate_id: i64) -> Result<Candidate, ApiError> {
    let candidate = sqlx::query_as::<_, CandidateRecord>(
        "SELECT id, name, skills FROM candidates WHERE id = ?",
    )
    .bind(candidate_id)
    .fetch_optional(pool)
    .await?;

    candidate
        .map(Candidate::from)
        .ok_or_else(|| ApiError::NotFound(format!("candidate {candidate_id} not found")))
}
