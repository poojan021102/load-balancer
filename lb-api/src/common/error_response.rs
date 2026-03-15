use core::fmt;
use poem_openapi::Object;
use serde::{Deserialize, Serialize};
use std::error::Error;

#[derive(Object, Serialize, Debug, Deserialize)]
pub struct ErrorResponse {
    pub error_code: u64,
    pub message: String,
}

#[derive(Debug)]
pub struct InternalServerError {
    pub message: String,
}

impl fmt::Display for InternalServerError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Internal server error: {}", self.message)
    }
}

impl Error for InternalServerError {}

#[derive(Debug)]
pub struct Conflict {
    pub message: String,
}

impl fmt::Display for Conflict {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Conflict error: {}", self.message)
    }
}

impl Error for Conflict {}

#[derive(Debug)]
pub struct NotFound {
    pub message: String,
}

impl fmt::Display for NotFound {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "NotFound error: {}", self.message)
    }
}

impl Error for NotFound {}
