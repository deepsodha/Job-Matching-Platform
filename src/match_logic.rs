use std::collections::HashSet;

pub fn calculate_match(candidate_skills: &[String], job_skills: &[String]) -> (usize, Vec<String>) {
    let job_set: HashSet<String> = job_skills.iter().map(|s| s.to_lowercase()).collect();
    let mut shared = Vec::new();
    for skill in candidate_skills {
        let normalized = skill.to_lowercase();
        if job_set.contains(&normalized)
            && !shared
                .iter()
                .any(|s: &String| s.eq_ignore_ascii_case(skill))
        {
            shared.push(skill.clone());
        }
    }
    (shared.len(), shared)
}
