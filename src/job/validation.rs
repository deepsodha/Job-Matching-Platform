use crate::error::ApiError;
use crate::validation::validate_skills;
use super::CreateJobRequest;

pub fn validate_job_request(req: &CreateJobRequest) -> Result<(), ApiError> {
    if req.title.trim().is_empty() {
        return Err(ApiError::Validation("title must not be empty".into()));
    }
    validate_skills(&req.required_skills, "required_skills")?;
    Ok(())
}
