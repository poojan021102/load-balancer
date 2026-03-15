use crate::{common::error_response::InternalServerError, services::dto::GetAllServers};
use sqlx::{Pool, Postgres, query, query_as};
use tracing::error;

pub struct ServerRepository {
    db: Pool<Postgres>,
}

impl ServerRepository {
    pub fn new(db: Pool<Postgres>) -> Self {
        Self { db }
    }

    pub async fn check_already_exists(
        &self,
        host_name: &str,
        port: &str,
    ) -> Result<bool, InternalServerError> {
        let existing_server = query!(
            "SELECT host_name FROM backend_servers WHERE host_name = $1 AND port = $2",
            host_name,
            port
        )
        .fetch_optional(&self.db)
        .await
        .map_err(|e| {
            error!("Error while checking for conflict: {}", e.to_string());
            InternalServerError {
                message: "Failed to check server existence".to_string(),
            }
        })?;

        Ok(existing_server.is_some())
    }

    pub async fn add_servers(
        &self,
        host_name: String,
        port: String,
        healthy: bool,
    ) -> Result<(), InternalServerError> {
        // Insert the server
        let insert_status = query!(
            "INSERT INTO backend_servers (host_name, port, is_healthy) VALUES ($1, $2, $3)",
            host_name,
            port,
            healthy
        )
        .execute(&self.db)
        .await;

        insert_status.map_err(|e| {
            error!(
                "Error while inserting new host: {}{}: {}",
                host_name,
                port,
                e.to_string()
            );
            InternalServerError {
                message: format!("Unable to insert host {}:{}", host_name, port),
            }
        })?;

        Ok(())
    }

    pub async fn delete_servers(
        &self,
        host_name: String,
        port: String,
    ) -> Result<(), InternalServerError> {
        let delete_status = query!(
            "DELETE FROM backend_servers WHERE host_name = $1 AND port = $2",
            host_name,
            port
        )
        .execute(&self.db)
        .await;

        delete_status.map_err(|e| {
            error!(
                "Error while deleting server: {}:{} : {}",
                host_name,
                port,
                e.to_string()
            );
            InternalServerError {
                message: format!("Unable to delete server {}:{}", host_name, port),
            }
        })?;
        Ok(())
    }

    pub async fn get_all_servers(&self) -> Result<Vec<GetAllServers>, InternalServerError> {
        let all_results = query_as!(
            GetAllServers,
            "SELECT host_name, port, is_healthy FROM backend_servers"
        )
        .fetch_all(&self.db)
        .await;

        let all_results = all_results.map_err(|e| {
            error!("Error while finding all servers: {}", e.to_string());
            InternalServerError {
                message: "Error while getting all servers".to_string(),
            }
        })?;

        Ok(all_results)
    }
}
