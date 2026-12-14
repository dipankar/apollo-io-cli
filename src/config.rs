//! API key, config file and base URL resolution.
//!
//! The API key is read from `APOLLO_API_KEY` first, then from the config file
//! written by `apollo auth login` (`$XDG_CONFIG_HOME/apollo-io-cli/config.json`,
//! falling back to `~/.config/apollo-io-cli/config.json`; override the path
//! with `APOLLO_CONFIG`).

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

pub const DEFAULT_BASE_URL: &str = "https://api.apollo.io/api/v1";
pub const ENV_API_KEY: &str = "APOLLO_API_KEY";
pub const ENV_BASE_URL: &str = "APOLLO_BASE_URL";
pub const ENV_CONFIG: &str = "APOLLO_CONFIG";

/// Where the API key came from.
#[derive(Debug, Clone, PartialEq)]
pub enum KeySource {
    Env,
    ConfigFile(PathBuf),
}

impl KeySource {
    pub fn describe(&self) -> String {
        match self {
            KeySource::Env => format!("env:{}", ENV_API_KEY),
            KeySource::ConfigFile(p) => format!("config:{}", p.display()),
        }
    }
}

/// Base URL for the Apollo API. `APOLLO_BASE_URL` overrides it (proxies, tests).
pub fn base_url() -> String {
    env::var(ENV_BASE_URL)
        .ok()
        .filter(|v| !v.trim().is_empty())
        .map(|v| v.trim_end_matches('/').to_string())
        .unwrap_or_else(|| DEFAULT_BASE_URL.to_string())
}

/// Path of the config file, if a home/config directory can be determined.
pub fn config_path() -> Option<PathBuf> {
    if let Some(p) = env::var_os(ENV_CONFIG).filter(|v| !v.is_empty()) {
        return Some(PathBuf::from(p));
    }
    let base = env::var_os("XDG_CONFIG_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| env::var_os("APPDATA").map(PathBuf::from))
        .or_else(|| env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
    Some(base.join("apollo-io-cli").join("config.json"))
}

/// Resolve the API key: environment variable first, then the config file.
pub fn resolve_api_key() -> Result<(String, KeySource), String> {
    if let Ok(key) = env::var(ENV_API_KEY) {
        if !key.trim().is_empty() {
            return Ok((key.trim().to_string(), KeySource::Env));
        }
    }
    if let Some(path) = config_path() {
        if let Some(key) = read_key_from_file(&path)? {
            return Ok((key, KeySource::ConfigFile(path)));
        }
    }
    Err(format!(
        "Missing API key. Set the {} environment variable or run 'apollo auth login'.",
        ENV_API_KEY
    ))
}

fn read_key_from_file(path: &Path) -> Result<Option<String>, String> {
    let text = match fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("Cannot read config file {}: {}", path.display(), e)),
    };
    let value: serde_json::Value = serde_json::from_str(&text)
        .map_err(|e| format!("Invalid config file {}: {}", path.display(), e))?;
    Ok(value
        .get("api_key")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|k| !k.is_empty())
        .map(String::from))
}

/// Write the API key to the config file with owner-only permissions (0600 on Unix).
pub fn save_api_key(path: &Path, key: &str) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("Cannot create {}: {}", dir.display(), e))?;
    }
    let body = serde_json::to_string_pretty(&serde_json::json!({ "api_key": key }))
        .map_err(|e| e.to_string())?;

    let mut options = fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options
        .open(path)
        .map_err(|e| format!("Cannot write {}: {}", path.display(), e))?;
    // If the file already existed with wider permissions, tighten them.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o600))
            .map_err(|e| format!("Cannot set permissions on {}: {}", path.display(), e))?;
    }
    std::io::Write::write_all(&mut file, body.as_bytes())
        .map_err(|e| format!("Cannot write {}: {}", path.display(), e))
}

/// Redact a secret for display: only the last four characters are shown.
pub fn redact(secret: &str) -> String {
    let chars: Vec<char> = secret.chars().collect();
    if chars.len() <= 8 {
        return "****".to_string();
    }
    let tail: String = chars[chars.len() - 4..].iter().collect();
    format!("****{}", tail)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redact_hides_all_but_last_four() {
        assert_eq!(redact("abcdefghijklmnop"), "****mnop");
        assert_eq!(redact("short"), "****");
        assert!(!redact("supersecretkey123").contains("secret"));
    }

    #[test]
    fn save_and_read_key_roundtrip_with_0600() {
        let dir = env::temp_dir().join(format!("apollo-cli-test-{}", std::process::id()));
        let path = dir.join("nested").join("config.json");
        save_api_key(&path, "key_1234567890").unwrap();
        assert_eq!(
            read_key_from_file(&path).unwrap().as_deref(),
            Some("key_1234567890")
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(&path).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o600);
        }
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn missing_config_file_is_not_an_error() {
        let path = env::temp_dir().join("apollo-cli-test-does-not-exist.json");
        assert_eq!(read_key_from_file(&path).unwrap(), None);
    }
}
