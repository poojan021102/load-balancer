use dotenv::dotenv;
use lb_api::services::{db::Repository, servers::ServersAPI};
use poem::{Route, Server, listener::TcpListener};
use poem_openapi::OpenApiService;
use sqlx::postgres::PgPoolOptions;
use std::env;
use tracing::{error, info};
use tracing_subscriber::{EnvFilter, fmt};

#[tokio::main]
async fn main() -> Result<(), std::io::Error> {
    dotenv().ok();
    init_tracing();
    let db_url = env::var("DATABASE_URL");
    if db_url.is_err() {
        error!("Database URL not set");
        panic!("Database URL not set");
    }
    let db_url = db_url.unwrap();
    let db = PgPoolOptions::new().connect(&db_url).await;

    if db.is_err() {
        error!("Unable to connect to database");
        panic!("Unable to connect to database");
    }
    let db = db.unwrap();
    let port = env::var("LB_PORT").unwrap_or("8081".to_string());
    info!("Starting load balancer API");

    let server_service = OpenApiService::new(
        ServersAPI::new(Repository::new(db)),
        "Manage Server API",
        "0.0.1",
    );

    let swagger_docs = server_service.swagger_ui();

    let app = Route::new()
        .nest("/", server_service)
        .nest("/docs", swagger_docs);

    let _ = Server::new(TcpListener::bind(format!("0.0.0.0:{}", port)))
        .run(app)
        .await;
    Ok(())
}

fn init_tracing() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    fmt().with_env_filter(filter).init();
}
