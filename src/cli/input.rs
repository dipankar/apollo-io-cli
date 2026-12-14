use std::io::{self, IsTerminal, Read};

use crate::api::ApiError;

/// Reads JSON input from the `--data` argument or stdin.
///
/// `--data -` always reads stdin. Without `--data`, stdin is read only when
/// `allow_stdin` is set and stdin is not a terminal; otherwise `{}` is used.
pub fn read_json_input(
    data: Option<&str>,
    allow_stdin: bool,
) -> Result<serde_json::Value, ApiError> {
    match data {
        Some("-") => read_from_stdin(),
        Some(data) => parse_json(data),
        None if allow_stdin && !io::stdin().is_terminal() => read_from_stdin(),
        None => Ok(serde_json::json!({})),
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

pub fn parse_json(input: &str) -> Result<serde_json::Value, ApiError> {
    serde_json::from_str(input.trim())
        .map_err(|e| ApiError::InvalidInput(format!("Invalid JSON: {}", e)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_data_argument() {
        let v = read_json_input(Some(r#" {"a": 1} "#), false).unwrap();
        assert_eq!(v["a"], 1);
    }

    #[test]
    fn invalid_json_is_usage_error() {
        let err = read_json_input(Some("{nope"), false).unwrap_err();
        assert_eq!(err.code(), "invalid_input");
        assert_eq!(err.exit_code(), 2);
    }

    #[test]
    fn no_data_without_stdin_is_empty_object() {
        assert_eq!(read_json_input(None, false).unwrap(), serde_json::json!({}));
    }
}
