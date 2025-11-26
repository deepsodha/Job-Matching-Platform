use serde::{Deserialize, Serialize};
use sqlx::types::Json;
use sqlx::FromRow;

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub struct Job {
    pub id: i64,
    pub title: String,
    pub description: Option<String>,
    pub required_skills: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateJobRequest {
    pub title: String,
    pub description: Option<String>,
    pub required_skills: Vec<String>,
}

#[derive(FromRow)]
pub struct JobRecord {
    pub id: i64,
    pub title: String,
    pub description: Option<String>,
    pub required_skills: Json<Vec<String>>,
}

impl From<JobRecord> for Job {
    fn from(record: JobRecord) -> Self {
        Job {
            id: record.id,
            title: record.title,
            description: record.description,
            required_skills: record.required_skills.0,
        }
    }
}
