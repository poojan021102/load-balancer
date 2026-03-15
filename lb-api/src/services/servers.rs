use crate::common::error_response::{Conflict, NotFound};
use crate::services::db::Repository;
use crate::services::dto::{
    AddServerDTO, AddServerResponse, DeleteServerDTO, DeleteServerResponse, GetAllServersResponse,
};
use crate::services::tags::ApiTags;
use poem_openapi::OpenApi;
use poem_openapi::payload::Json;

pub struct ServersAPI {
    repository: Repository,
}

impl ServersAPI {
    pub fn new(repository: Repository) -> Self {
        Self { repository }
    }
}

#[OpenApi(tag = "ApiTags::Server")]
impl ServersAPI {
    /// Use to add new servers
    #[oai(path = "/servers", method = "post")]
    async fn add_servers(&self, Json(request): Json<AddServerDTO>) -> AddServerResponse {
        match self
            .repository
            .server_repository()
            .check_already_exists(&request.host_name, &request.port)
            .await
        {
            Err(e) => {
                return e.into();
            }
            Ok(value) => {
                if value {
                    return Conflict {
                        message: format!(
                            "Given server {}:{} already exists",
                            request.host_name, request.port
                        ),
                    }
                    .into();
                }
            }
        };

        match self
            .repository
            .server_repository()
            .add_servers(request.host_name, request.port, request.is_healthy)
            .await
        {
            Err(e) => return e.into(),
            Ok(_) => return AddServerResponse::Created,
        };
    }

    /// Used to delete servers
    #[oai(path = "/servers", method = "delete")]
    async fn delete_server(&self, Json(request): Json<DeleteServerDTO>) -> DeleteServerResponse {
        match self
            .repository
            .server_repository()
            .check_already_exists(&request.host_name, &request.port)
            .await
        {
            Err(e) => {
                return e.into();
            }
            Ok(value) => {
                if !value {
                    return NotFound {
                        message: format!(
                            "Given server {}:{} does not exists",
                            request.host_name, request.port
                        ),
                    }
                    .into();
                }
            }
        };

        match self
            .repository
            .server_repository()
            .delete_servers(request.host_name, request.port)
            .await
        {
            Ok(_) => {
                return DeleteServerResponse::NoContent;
            }
            Err(e) => {
                return e.into();
            }
        }
    }

    /// Used to get all servers
    #[oai(path = "/servers", method = "get")]
    async fn get_all_servers(&self) -> GetAllServersResponse {
        match self.repository.server_repository().get_all_servers().await {
            Ok(result) => {
                return GetAllServersResponse::AllServers(Json(result));
            }
            Err(e) => {
                return e.into();
            }
        }
    }
}
