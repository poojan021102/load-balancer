use entity::backend_servers::{Column, Entity as BackendServerEntity};
use sea_orm::{ColumnTrait, DatabaseConnection, DbErr, EntityTrait, QueryFilter};

pub struct BackendServerRepository {
    db_instance: DatabaseConnection,
}

impl BackendServerRepository {
    pub fn new(db_instance: DatabaseConnection) -> Self {
        Self { db_instance }
    }

    pub async fn get_all_healthy_backend_servers(&self) -> Result<Vec<(String, String)>, DbErr> {
        let all_models = BackendServerEntity::find()
            .filter(Column::IsHealthy.eq(true))
            .all(&self.db_instance)
            .await?;
        Ok(all_models
            .iter()
            .map(|model| (model.host_name.clone(), model.port.clone()))
            .collect())
    }
}
