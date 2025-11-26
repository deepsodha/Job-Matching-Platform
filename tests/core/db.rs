use job_matching_platform::db::ensure_sqlite_directory;
use std::fs;

#[test]
fn ensure_sqlite_directory_creates_path() {
    let mut path = std::env::temp_dir();
    path.push(format!("job_matching_test_{}", uuid_suffix()));
    let db_path = path.join("nested/db.sqlite");
    let url = format!("sqlite://{}", db_path.to_string_lossy());

    ensure_sqlite_directory(&url).expect("should create directories");
    assert!(db_path.parent().unwrap().exists());

    let _ = fs::remove_dir_all(path);
}

fn uuid_suffix() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    format!("{nanos}")
}
