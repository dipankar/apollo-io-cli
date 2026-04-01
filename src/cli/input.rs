use std::io::{self, Read};

use crate::api::ApiError;

/// Reads JSON input from either the --data argument or stdin
pub fn read_json_input(data: Option<&str>) -> Result<serde_json::Value, ApiError> {
    match data {
        Some("-") => read_from_stdin(),
        Some(data) => parse_json(data),
        None => {
            // Check if stdin has data (not a tty)
            if !atty::is(atty::Stream::Stdin) {
                read_from_stdin()
            } else {
                // Return empty object if no input provided
                Ok(serde_json::json!({}))
            }
        }
    }
}

fn read_from_stdin() -> Result<serde_json::Value, ApiError> {
    let mut buffer = String::new();
    io::stdin()
        .read_to_string(&mut buffer)
        .map_err(|e| ApiError::InvalidInput(format!("Failed to read stdin: {}", e)))?;

    if buffer.trim().is_empty() {
        return Ok(serde_json::json!({}));
    }

    parse_json(&buffer)
}

fn parse_json(input: &str) -> Result<serde_json::Value, ApiError> {
    serde_json::from_str(input.trim())
        .map_err(|e| ApiError::InvalidInput(format!("Invalid JSON: {}", e)))
}

/// Merges two JSON objects, with the second taking precedence
#[allow(dead_code)]
pub fn merge_json(base: serde_json::Value, overlay: serde_json::Value) -> serde_json::Value {
    match (base, overlay) {
        (serde_json::Value::Object(mut base_map), serde_json::Value::Object(overlay_map)) => {
            for (key, value) in overlay_map {
                base_map.insert(key, value);
            }
            serde_json::Value::Object(base_map)
        }
        (_, overlay) => overlay,
    }
}
