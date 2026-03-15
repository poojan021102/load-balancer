use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(BackendServers::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(BackendServers::Id).uuid()
                    .not_null()
                    .default(Expr::cust("gen_random_uuid()"))
                    .primary_key())
                    .col(ColumnDef::new(BackendServers::HostName).string().not_null())
                    .col(ColumnDef::new(BackendServers::Port).string().not_null())
                    .col(ColumnDef::new(BackendServers::IsHealthy).boolean().not_null().default(true))
                    .to_owned(),
            )
            .await?;
        manager
            .create_index(
                Index::create()
                    .table(BackendServers::Table)
                    .name("idx-unique-host_name-port")
                    .col(BackendServers::HostName)
                    .col(BackendServers::Port)
                    .unique()
                    .to_owned(),
            )
            .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // Drop the index
        manager
            .drop_index(
                Index::drop()
                    .table(BackendServers::Table)
                    .name("idx-unique-host_name-port")
                    .to_owned(),
            )
            .await?;
        manager
            .drop_table(Table::drop().table(BackendServers::Table).to_owned())
            .await
    }
}

#[derive(DeriveIden)]
enum BackendServers{
    Table,
    Id,
    HostName,
    Port,
    IsHealthy
}
