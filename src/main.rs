use job_matching_platform::server;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    server::run().await
}
