use crate::common::error_response::{Conflict, ErrorResponse, InternalServerError, NotFound};
use poem::Error;
use poem_openapi::{ApiResponse, Object, payload::Json};

fn default_health_value() -> bool {
    true
}

#[derive(Object)]
pub struct AddServerDTO {
    /// Must be a valid hostname (e.g., "example.com" or "localhost")
    pub host_name: String,

    pub port: String,

    #[oai(default = "default_health_value")]
    pub is_healthy: bool,
}

#[derive(Object)]
pub struct DeleteServerDTO {
    /// Must be a valid hostname (e.g., "example.com" or "localhost")
    #[oai(validator(pattern = r"^([a-zA-Z0-0-]+\.)*[a-zA-Z0-9-]+\.[a-z]{2,}$|localhost"))]
    pub host_name: String,

    pub port: String,
}

#[derive(Debug, ApiResponse)]
#[oai(bad_request_handler = "bad_request_handler")]
pub enum AddServerResponse {
    #[oai(status = 500)]
    InternalServerError(Json<ErrorResponse>),

    #[oai(status = 400)]
    BadRequest(Json<ErrorResponse>),

    #[oai(status = 201)]
    Created,

    #[oai(status = 409)]
    Conflict(Json<ErrorResponse>),
}

#[derive(Debug, ApiResponse)]
pub enum DeleteServerResponse {
    #[oai(status = 500)]
    InternalServerError(Json<ErrorResponse>),

    #[oai(status = 204)]
    NoContent,

    #[oai(status = 404)]
    NotFound(Json<ErrorResponse>),
}

impl From<NotFound> for DeleteServerResponse {
    fn from(value: NotFound) -> Self {
        Self::NotFound(Json(ErrorResponse {
            error_code: 404,
            message: value.message,
        }))
    }
}

fn bad_request_handler(error: Error) -> AddServerResponse {
    AddServerResponse::BadRequest(Json(ErrorResponse {
        error_code: 400,
        message: error.to_string(),
    }))
}

impl From<InternalServerError> for AddServerResponse {
    fn from(value: InternalServerError) -> Self {
        Self::InternalServerError(Json(ErrorResponse {
            error_code: 500,
            message: value.message,
        }))
    }
}

impl From<InternalServerError> for DeleteServerResponse {
    fn from(value: InternalServerError) -> Self {
        Self::InternalServerError(Json(ErrorResponse {
            error_code: 500,
            message: value.message,
        }))
    }
}

impl From<Conflict> for AddServerResponse {
    fn from(value: Conflict) -> Self {
        Self::Conflict(Json(ErrorResponse {
            error_code: 409,
            message: value.message,
        }))
    }
}

#[derive(Object)]
pub struct GetAllServers {
    pub host_name: String,
    pub port: String,
    pub is_healthy: bool,
}

#[derive(ApiResponse)]
pub enum GetAllServersResponse {
    #[oai(status = 200)]
    AllServers(Json<Vec<GetAllServers>>),

    #[oai(status = 500)]
    InternalServerError(Json<ErrorResponse>),
}

impl From<InternalServerError> for GetAllServersResponse {
    fn from(value: InternalServerError) -> Self {
        Self::InternalServerError(Json(ErrorResponse {
            error_code: 500,
            message: value.message,
        }))
    }
}
