pub mod backend_server_repository;

use sea_orm::DatabaseConnection;

use crate::backend_server_repository::BackendServerRepository;

#[derive(Clone)]
pub struct DBRepository {
    db_connection: DatabaseConnection,
}

impl DBRepository {
    pub fn new(db_connection: DatabaseConnection) -> Self {
        Self { db_connection }
    }
    pub fn get_instance(&self) -> &DatabaseConnection {
        &self.db_connection
    }

    pub fn backend_server_repository(&self) -> BackendServerRepository {
        BackendServerRepository::new(self.db_connection.clone())
    }
}
