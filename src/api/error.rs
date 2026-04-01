use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ApiError {
    #[error("HTTP request failed: {0}")]
    Request(#[from] reqwest::Error),

    #[error("JSON serialization error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("API error: {message}")]
    Api { code: String, message: String },

    #[error("Configuration error: {0}")]
    Config(String),

    #[error("Invalid input: {0}")]
    InvalidInput(String),
}

#[derive(Serialize, Deserialize, Debug)]
pub struct ErrorDetail {
    pub code: String,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<serde_json::Value>,
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(untagged)]
pub enum ApiResponse<T> {
    Success { success: bool, data: T },
    Error { success: bool, error: ErrorDetail },
}

impl<T: Serialize> ApiResponse<T> {
    pub fn success(data: T) -> Self {
        ApiResponse::Success {
            success: true,
            data,
        }
    }
}

impl ApiResponse<()> {
    pub fn error(code: impl Into<String>, message: impl Into<String>) -> Self {
        ApiResponse::Error {
            success: false,
            error: ErrorDetail {
                code: code.into(),
                message: message.into(),
                details: None,
            },
        }
    }

    #[allow(dead_code)]
    pub fn error_with_details(
        code: impl Into<String>,
        message: impl Into<String>,
        details: serde_json::Value,
    ) -> Self {
        ApiResponse::Error {
            success: false,
            error: ErrorDetail {
                code: code.into(),
                message: message.into(),
                details: Some(details),
            },
        }
    }
}

impl From<ApiError> for ApiResponse<()> {
    fn from(err: ApiError) -> Self {
        match err {
            ApiError::Request(e) => ApiResponse::error("request_error", e.to_string()),
            ApiError::Json(e) => ApiResponse::error("json_error", e.to_string()),
            ApiError::Api { code, message } => ApiResponse::error(code, message),
            ApiError::Config(msg) => ApiResponse::error("config_error", msg),
            ApiError::InvalidInput(msg) => ApiResponse::error("invalid_input", msg),
        }
    }
}

pub fn print_error(err: ApiError) {
    let response: ApiResponse<()> = err.into();
    println!("{}", serde_json::to_string_pretty(&response).unwrap());
}

pub fn print_success<T: Serialize>(data: T) {
    let response = ApiResponse::success(data);
    println!("{}", serde_json::to_string_pretty(&response).unwrap());
}
