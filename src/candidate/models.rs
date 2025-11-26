use serde::{Deserialize, Serialize};
use sqlx::types::Json;
use sqlx::FromRow;

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub struct Candidate {
    pub id: i64,
    pub name: String,
    pub skills: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateCandidateRequest {
    pub name: String,
    pub skills: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MatchResult {
    pub job_id: i64,
    pub title: String,
    pub match_score: usize,
    pub shared_skills: Vec<String>,
}

#[derive(FromRow)]
pub struct CandidateRecord {
    pub id: i64,
    pub name: String,
    pub skills: Json<Vec<String>>,
}

impl From<CandidateRecord> for Candidate {
    fn from(record: CandidateRecord) -> Self {
        Candidate {
            id: record.id,
            name: record.name,
            skills: record.skills.0,
        }
    }
}
