use crate::error::ApiError;
use crate::validation::validate_skills;
use super::CreateCandidateRequest;

pub fn validate_candidate_request(req: &CreateCandidateRequest) -> Result<(), ApiError> {
    if req.name.trim().is_empty() {
        return Err(ApiError::Validation("name must not be empty".into()));
    }
    validate_skills(&req.skills, "skills")?;
    Ok(())
}
