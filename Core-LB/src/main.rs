use db::DBRepository;
use dotenv::dotenv;
use lb_core::LoadBalancerCore;
use migration::{Migrator, MigratorTrait};
use sea_orm::Database;
use std::env;
use std::process::{Command, Stdio};
use tracing::{error, info};
use tracing_subscriber::{EnvFilter, fmt};

#[tokio::main]
async fn main() {
    dotenv().ok();
    init_tracing();

    // Start keepalived configuration in background
    start_keepalived_service();

    let db_url = env::var("DATABASE_URL");
    if db_url.is_err() {
        error!("Database URL not set");
        panic!("Database URL not set");
    }
    let db_url = db_url.unwrap();
    let db = Database::connect(db_url).await;
    if db.is_err() {
        error!("Unable to connect to database");
        panic!("Unable to connect to database");
    }
    let db = db.unwrap();
    if Migrator::up(&db, None).await.is_err() {
        error!("Unable to run migrations");
        panic!("Unable to run migrations");
    }
    let repo = DBRepository::new(db);
    info!("Starting load balancer");
    let port = env::var("LB_PORT").unwrap_or("8080".to_string());
    let _ = LoadBalancerCore::new(repo).start(port).await;
}

fn init_tracing() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    fmt().with_env_filter(filter).init();
}

fn start_keepalived_service() {
    // Spawn keepalived configuration script as a background task
    std::thread::spawn(|| {
        match Command::new("/usr/local/bin/configure-keepalived.sh")
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
        {
            Ok(mut child) => {
                info!("Keepalived configuration script started");
                // Optional: wait for the child process or let it run in background
                // For keepalived, we want it to run continuously
                let _ = child.wait();
            }
            Err(e) => {
                error!("Failed to start keepalived configuration script: {}", e);
            }
        }
    });

    // Give keepalived a moment to start up
    std::thread::sleep(std::time::Duration::from_secs(1));
}
