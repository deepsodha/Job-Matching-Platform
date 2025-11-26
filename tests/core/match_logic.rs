use job_matching_platform::match_logic::calculate_match;

#[test]
fn match_logic_handles_case_and_duplicates() {
    let candidate_skills = vec!["Rust".into(), "rust".into(), "SQL".into()];
    let job_skills = vec!["rust".into(), "sql".into(), "docker".into()];

    let (score, shared) = calculate_match(&candidate_skills, &job_skills);
    assert_eq!(score, 2);
    assert_eq!(shared, vec!["Rust".to_string(), "SQL".to_string()]);
}
