use sqlx::{Pool, Postgres};

use crate::services::db::server_repository::ServerRepository;

pub mod server_repository;

pub struct Repository {
    db: Pool<Postgres>,
}

impl Repository {
    pub fn new(db: Pool<Postgres>) -> Self {
        Self { db }
    }

    pub fn server_repository(&self) -> ServerRepository {
        ServerRepository::new(self.db.clone())
    }
}
