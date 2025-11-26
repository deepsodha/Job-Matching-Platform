use crate::error::ApiError;

pub fn validate_skills(skills: &[String], field: &str) -> Result<(), ApiError> {
    if skills.is_empty() {
        return Err(ApiError::Validation(format!("{field} must not be empty")));
    }
    if skills.iter().any(|skill| skill.trim().is_empty()) {
        return Err(ApiError::Validation(format!(
            "{field} must not contain empty skills"
        )));
    }
    Ok(())
}
