use sqlx::{Pool, Postgres, query, query_as};
use std::time::Duration;
use tokio::{net::TcpStream, task, time::timeout};
use tracing::{error, info};

pub struct HealthChecker {
    db: Pool<Postgres>,
}

struct AllServersResponse {
    host_name: String,
    port: String,
}

impl HealthChecker {
    pub fn new(db: Pool<Postgres>) -> Self {
        Self { db }
    }

    pub async fn check_health(&self) {
        let all_servers = query_as!(
            AllServersResponse,
            "SELECT host_name, port FROM backend_servers"
        )
        .fetch_all(&self.db)
        .await;

        if let Err(e) = all_servers {
            error!("Unable to fetch all servers: {}", e.to_string());
            return;
        }

        let all_servers = all_servers.unwrap();
        let mut handles = vec![];
        info!("Found {} servers", all_servers.len());

        for server in all_servers {
            let host_name = server.host_name.clone();
            let port = server.port.clone();
            let db = self.db.clone();

            let handle = task::spawn(async move {
                let is_healthy = Self::check_server_health(&host_name, &port).await;
                info!(
                    "Setting health: {} for host_name: {}, port: {}",
                    is_healthy, host_name, port
                );
                if let Err(e) = Self::update_server_status(&db, &host_name, &port, is_healthy).await
                {
                    error!(
                        "Failed to update server status: {}, host_name: {}, port: {}",
                        e.to_string(),
                        host_name,
                        port
                    );
                }
            });

            handles.push(handle);
        }

        for handle in handles {
            let _ = handle.await;
        }
    }

    async fn check_server_health(host: &str, port: &str) -> bool {
        let addr = format!("{}:{}", host, port);
        match timeout(Duration::from_secs(5), TcpStream::connect(&addr)).await {
            Ok(Ok(_)) => true,
            _ => false,
        }
    }

    async fn update_server_status(
        db: &Pool<Postgres>,
        host: &str,
        port: &str,
        is_healthy: bool,
    ) -> Result<(), sqlx::Error> {
        query!(
            "UPDATE backend_servers SET is_healthy = $1 WHERE host_name = $2 AND port = $3",
            is_healthy,
            host,
            port
        )
        .execute(db)
        .await?;
        Ok(())
    }
}
