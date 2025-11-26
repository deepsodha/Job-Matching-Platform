use job_matching_platform::candidate::validation::validate_candidate_request;
use job_matching_platform::job::validation::validate_job_request;
use job_matching_platform::validation::validate_skills;
use job_matching_platform::{candidate, job};

#[test]
fn validate_job_request_catches_errors() {
    let bad_title = job::CreateJobRequest {
        title: "   ".into(),
        description: None,
        required_skills: vec!["rust".into()],
    };
    assert!(validate_job_request(&bad_title).is_err());

    let bad_skills = job::CreateJobRequest {
        title: "ok".into(),
        description: None,
        required_skills: vec!["".into()],
    };
    assert!(validate_job_request(&bad_skills).is_err());
}

#[test]
fn validate_candidate_request_catches_errors() {
    let bad_name = candidate::CreateCandidateRequest {
        name: "".into(),
        skills: vec!["rust".into()],
    };
    assert!(validate_candidate_request(&bad_name).is_err());

    let bad_skills = candidate::CreateCandidateRequest {
        name: "ok".into(),
        skills: vec!["   ".into()],
    };
    assert!(validate_candidate_request(&bad_skills).is_err());
}

#[test]
fn validate_skills_helper_happy_path_and_failures() {
    let ok = vec!["rust".to_string(), "sql".to_string()];
    assert!(validate_skills(&ok, "skills").is_ok());

    let empty: Vec<String> = vec![];
    assert!(validate_skills(&empty, "skills").is_err());

    let with_blank = vec!["rust".to_string(), "   ".to_string()];
    assert!(validate_skills(&with_blank, "skills").is_err());
}
