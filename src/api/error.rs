use serde::Serialize;
use thiserror::Error;

/// Process exit codes. These are part of the CLI's documented contract.
pub mod exit {
    pub const OK: i32 = 0;
    pub const GENERAL: i32 = 1;
    pub const USAGE: i32 = 2;
    pub const AUTH: i32 = 3;
    pub const NOT_FOUND: i32 = 4;
    pub const RATE_LIMITED: i32 = 5;
    pub const NETWORK: i32 = 6;
}

#[derive(Error, Debug)]
pub enum ApiError {
    #[error("HTTP request failed: {0}")]
    Request(#[from] reqwest::Error),

    #[error("JSON serialization error: {0}")]
    Json(#[from] serde_json::Error),

    /// Non-2xx response from the Apollo API.
    #[error("API error: {message}")]
    Api {
        status: u16,
        message: String,
        /// Seconds to wait before retrying, from the `Retry-After` header.
        retry_after: Option<u64>,
    },

    #[error("Configuration error: {0}")]
    Config(String),

    #[error("Invalid input: {0}")]
    InvalidInput(String),
}

impl ApiError {
    /// Stable machine-readable error code. API errors keep the HTTP status
    /// as their code (e.g. "429"), as in earlier releases.
    pub fn code(&self) -> String {
        match self {
            ApiError::Request(e) if e.is_timeout() => "timeout".to_string(),
            ApiError::Request(_) => "request_error".to_string(),
            ApiError::Json(_) => "json_error".to_string(),
            ApiError::Api { status, .. } => status.to_string(),
            ApiError::Config(_) => "config_error".to_string(),
            ApiError::InvalidInput(_) => "invalid_input".to_string(),
        }
    }

    pub fn message(&self) -> String {
        match self {
            ApiError::Request(e) => e.to_string(),
            ApiError::Json(e) => e.to_string(),
            ApiError::Api { message, .. } => message.clone(),
            ApiError::Config(m) | ApiError::InvalidInput(m) => m.clone(),
        }
    }

    pub fn exit_code(&self) -> i32 {
        match self {
            ApiError::Request(_) => exit::NETWORK,
            ApiError::Json(_) => exit::GENERAL,
            ApiError::Api { status, .. } => match status {
                401 | 403 => exit::AUTH,
                404 => exit::NOT_FOUND,
                429 => exit::RATE_LIMITED,
                _ => exit::GENERAL,
            },
            ApiError::Config(_) => exit::AUTH,
            ApiError::InvalidInput(_) => exit::USAGE,
        }
    }

    pub fn hint(&self) -> Option<String> {
        let hint = match self {
            ApiError::Request(e) if e.is_timeout() => {
                "The request timed out; raise --timeout or retry later.".to_string()
            }
            ApiError::Request(_) => {
                "Could not reach the Apollo API; check your network connection.".to_string()
            }
            ApiError::Json(_) => return None,
            ApiError::Api {
                status,
                retry_after,
                ..
            } => match status {
                401 => "Check the API key (APOLLO_API_KEY or 'apollo auth login'); verify with 'apollo auth status --check'.".to_string(),
                403 => "This endpoint may require a master API key; check the key's permissions in Apollo.".to_string(),
                404 => "The resource or ID was not found; check the --id value.".to_string(),
                422 | 400 => "Apollo rejected the request body; see 'apollo docs <operation>' for parameters.".to_string(),
                429 => match retry_after {
                    Some(s) => format!("Rate limited by Apollo; retry after {} seconds. Check limits with 'apollo misc usage'.", s),
                    None => "Rate limited by Apollo; wait before retrying. Check limits with 'apollo misc usage'.".to_string(),
                },
                500..=599 => "Apollo returned a server error; retry later.".to_string(),
                _ => return None,
            },
            ApiError::Config(_) => {
                "Set APOLLO_API_KEY or run 'apollo auth login'.".to_string()
            }
            ApiError::InvalidInput(_) => {
                "Run 'apollo docs <operation>' for parameters, or 'apollo operations' for the list.".to_string()
            }
        };
        Some(hint)
    }

    /// The JSON error envelope printed on failure.
    pub fn to_json(&self) -> serde_json::Value {
        let mut error = serde_json::json!({
            "code": self.code(),
            "message": self.message(),
        });
        if let Some(hint) = self.hint() {
            error["hint"] = hint.into();
        }
        if let ApiError::Api {
            retry_after: Some(s),
            ..
        } = self
        {
            error["retry_after"] = (*s).into();
        }
        serde_json::json!({ "success": false, "error": error })
    }
}

/// Print the error envelope to stdout and return the exit code to use.
pub fn print_error(err: &ApiError) -> i32 {
    println!("{}", pretty(&err.to_json()));
    err.exit_code()
}

/// Print a success envelope (`{"success": true, "data": ...}`) to stdout.
pub fn print_success<T: Serialize>(data: T) {
    let envelope = serde_json::json!({ "success": true, "data": data });
    println!("{}", pretty(&envelope));
}

fn pretty(value: &serde_json::Value) -> String {
    // Serializing a serde_json::Value cannot fail.
    serde_json::to_string_pretty(value).unwrap_or_else(|_| value.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn api(status: u16) -> ApiError {
        ApiError::Api {
            status,
            message: "x".into(),
            retry_after: None,
        }
    }

    #[test]
    fn exit_codes_follow_contract() {
        assert_eq!(api(400).exit_code(), exit::GENERAL);
        assert_eq!(api(401).exit_code(), exit::AUTH);
        assert_eq!(api(403).exit_code(), exit::AUTH);
        assert_eq!(api(404).exit_code(), exit::NOT_FOUND);
        assert_eq!(api(422).exit_code(), exit::GENERAL);
        assert_eq!(api(429).exit_code(), exit::RATE_LIMITED);
        assert_eq!(api(500).exit_code(), exit::GENERAL);
        assert_eq!(ApiError::Config("k".into()).exit_code(), exit::AUTH);
        assert_eq!(ApiError::InvalidInput("k".into()).exit_code(), exit::USAGE);
    }

    #[test]
    fn error_envelope_is_backward_compatible() {
        let err = ApiError::Api {
            status: 429,
            message: "slow down".into(),
            retry_after: Some(30),
        };
        let v = err.to_json();
        assert_eq!(v["success"], false);
        assert_eq!(v["error"]["code"], "429");
        assert_eq!(v["error"]["message"], "slow down");
        assert_eq!(v["error"]["retry_after"], 30);
        assert!(v["error"]["hint"].as_str().unwrap().contains("30 seconds"));

        let v = ApiError::InvalidInput("bad".into()).to_json();
        assert_eq!(v["error"]["code"], "invalid_input");
        assert!(v["error"].get("retry_after").is_none());
    }
}
