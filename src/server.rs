use crate::db::{ensure_sqlite_directory, init_pool, run_migrations, AppState};
use crate::routes::configure_routes;
use actix_web::middleware::Logger;
use actix_web::{App, HttpServer};
use std::io;

pub async fn run() -> io::Result<()> {
    env_logger::init();

    let database_url = "sqlite://job_matching.db".to_string();

    ensure_sqlite_directory(&database_url)?;

    let pool = init_pool(&database_url, 5)
        .await
        .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;

    run_migrations(&pool)
        .await
        .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;

    let state = AppState::new(pool);
    let host = "127.0.0.1".to_string();
    let port: u16 = 8080;

    HttpServer::new(move || {
        App::new()
            .app_data(actix_web::web::Data::new(state.clone()))
            .wrap(Logger::default())
            .configure(configure_routes)
    })
        .bind((host.as_str(), port))?
        .run()
        .await
}
