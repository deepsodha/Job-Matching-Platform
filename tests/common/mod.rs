use sqlx::sqlite::SqliteConnectOptions;
use sqlx::SqlitePool;

#[allow(dead_code)]
pub async fn test_pool() -> SqlitePool {
    let options = SqliteConnectOptions::new()
        .filename(":memory:")
        .create_if_missing(true);

    let pool = sqlx::sqlite::SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(options)
        .await
        .expect("failed to create in-memory pool");

    sqlx::migrate!()
        .run(&pool)
        .await
        .expect("failed to run migrations for test");

    // Clear seeded data to control fixtures per test.
    sqlx::query("DELETE FROM jobs").execute(&pool).await.unwrap();
    sqlx::query("DELETE FROM candidates").execute(&pool).await.unwrap();

    pool
}
