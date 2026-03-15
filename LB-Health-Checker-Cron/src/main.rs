use dotenv::dotenv;
use lb_health_checker_cron::health_checker::HealthChecker;
use sqlx::postgres::PgPoolOptions;
use std::env;
use tokio::time::{Duration, sleep};
use tracing::{error, info};
use tracing_subscriber::{EnvFilter, fmt};

#[tokio::main]
async fn main() {
    dotenv().ok();
    init_tracing();
    info!("Starting Health checker cron job!");
    let db_url = env::var("DATABASE_URL");
    if db_url.is_err() {
        error!("Database URL not set");
        panic!("Database URL not set");
    }
    let db_url = db_url.unwrap();

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&db_url)
        .await;
    if let Err(_e) = pool {
        error!("Unable to connect to database");
        panic!("Unable to connect to database");
    }
    let pool = pool.unwrap();
    let health_checker = HealthChecker::new(pool);

    let minutes: u64 = env::var("MINUTES")
        .unwrap_or("1".to_string())
        .parse()
        .unwrap_or(1);

    loop {
        let _ = sleep(Duration::from_mins(minutes)).await;
        health_check(&health_checker).await;
    }
}

async fn health_check(health_checker: &HealthChecker) {
    info!("Running Job");
    health_checker.check_health().await;
}

fn init_tracing() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    fmt().with_env_filter(filter).init();
}
