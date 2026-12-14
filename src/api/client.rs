use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::time::Duration;

use reqwest::header::{HeaderMap, RETRY_AFTER};
use reqwest::{Client, Method, StatusCode, Url};

use super::error::ApiError;

/// A fully-resolved HTTP request, ready to send (or to print for `--dry-run`).
#[derive(Debug, Clone)]
pub struct PreparedRequest {
    pub method: Method,
    pub url: Url,
    pub body: Option<serde_json::Value>,
}

impl PreparedRequest {
    /// JSON description of the request with the API key redacted.
    pub fn describe(&self) -> serde_json::Value {
        serde_json::json!({
            "method": self.method.as_str(),
            "url": self.url.as_str(),
            "headers": {
                "X-Api-Key": "<redacted>",
                "Content-Type": "application/json",
            },
            "body": self.body,
        })
    }
}

/// Which failures may be retried for a request.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RetryMode {
    /// Read-only, credit-free request: retry 429, 502/503/504, timeouts and
    /// connection failures.
    Idempotent,
    /// Writes and credit-consuming calls: retry only when the request was
    /// certainly not processed (429 and failures to connect).
    RejectedOnly,
}

#[derive(Debug, Clone)]
pub struct ClientOptions {
    pub timeout: Duration,
    pub connect_timeout: Duration,
    pub max_retries: u32,
    pub base_delay: Duration,
    pub max_delay: Duration,
    /// Longest `Retry-After` we are willing to wait; longer waits fail fast
    /// with the rate-limit error instead.
    pub max_retry_after: Duration,
}

impl Default for ClientOptions {
    fn default() -> Self {
        Self {
            timeout: Duration::from_secs(60),
            connect_timeout: Duration::from_secs(10),
            max_retries: 3,
            base_delay: Duration::from_millis(500),
            max_delay: Duration::from_secs(30),
            max_retry_after: Duration::from_secs(60),
        }
    }
}

pub struct ApolloClient {
    http: Client,
    api_key: String,
    opts: ClientOptions,
}

impl ApolloClient {
    pub fn new(api_key: String, opts: ClientOptions) -> Result<Self, ApiError> {
        let http = Client::builder()
            .timeout(opts.timeout)
            .connect_timeout(opts.connect_timeout)
            .user_agent(concat!("apollo-io-cli/", env!("CARGO_PKG_VERSION")))
            .build()?;
        Ok(Self {
            http,
            api_key,
            opts,
        })
    }

    /// Send a request, retrying according to `mode`, and return the JSON body.
    pub async fn send(
        &self,
        req: &PreparedRequest,
        mode: RetryMode,
    ) -> Result<serde_json::Value, ApiError> {
        let mut attempt: u32 = 0;
        loop {
            let result = self.send_once(req).await;
            let delay = match &result {
                Ok(_) => return result,
                Err(err) => self.retry_delay(err, mode, attempt),
            };
            let Some(delay) = delay else {
                return result;
            };
            attempt += 1;
            eprintln!(
                "apollo: {} for {} {}; retrying in {:.1}s (attempt {}/{})",
                describe_failure(result.as_ref().err()),
                req.method,
                req.url.path(),
                delay.as_secs_f64(),
                attempt,
                self.opts.max_retries
            );
            tokio::time::sleep(delay).await;
        }
    }

    async fn send_once(&self, req: &PreparedRequest) -> Result<serde_json::Value, ApiError> {
        let mut builder = self
            .http
            .request(req.method.clone(), req.url.clone())
            .header("X-Api-Key", &self.api_key)
            .header("Content-Type", "application/json")
            .header("Cache-Control", "no-cache");
        if let Some(body) = &req.body {
            builder = builder.json(body);
        }
        let response = builder.send().await?;
        let status = response.status();
        let retry_after = parse_retry_after(response.headers());
        let body = response.text().await?;
        parse_response(status, &body, retry_after)
    }

    /// How long to wait before retrying `err`, or `None` to give up.
    fn retry_delay(&self, err: &ApiError, mode: RetryMode, attempt: u32) -> Option<Duration> {
        if attempt >= self.opts.max_retries {
            return None;
        }
        let backoff = backoff_delay(attempt, self.opts.base_delay, self.opts.max_delay);
        match err {
            ApiError::Api {
                status: 429,
                retry_after,
                ..
            } => match retry_after {
                Some(secs) => {
                    let wait = Duration::from_secs(*secs);
                    (wait <= self.opts.max_retry_after).then_some(wait)
                }
                None => Some(backoff),
            },
            ApiError::Api {
                status: 502..=504, ..
            } if mode == RetryMode::Idempotent => Some(backoff),
            ApiError::Request(e) if e.is_connect() => Some(backoff),
            ApiError::Request(e) if e.is_timeout() && mode == RetryMode::Idempotent => {
                Some(backoff)
            }
            _ => None,
        }
    }
}

fn describe_failure(err: Option<&ApiError>) -> String {
    match err {
        Some(ApiError::Api { status, .. }) => format!("HTTP {}", status),
        Some(ApiError::Request(e)) if e.is_timeout() => "timeout".to_string(),
        Some(ApiError::Request(_)) => "connection error".to_string(),
        _ => "error".to_string(),
    }
}

/// Exponential backoff with jitter: a random delay in `[d/2, d]` where
/// `d = min(base * 2^attempt, max)`.
pub fn backoff_delay(attempt: u32, base: Duration, max: Duration) -> Duration {
    let exp = base.saturating_mul(2u32.saturating_pow(attempt.min(16)));
    let capped = exp.min(max);
    let half = capped / 2;
    let jitter_range = capped.saturating_sub(half).as_millis() as u64;
    let jitter = if jitter_range == 0 {
        0
    } else {
        random_u64() % (jitter_range + 1)
    };
    half + Duration::from_millis(jitter)
}

fn random_u64() -> u64 {
    let mut h = RandomState::new().build_hasher();
    h.write_u128(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or_default(),
    );
    h.finish()
}

/// `Retry-After` as delta-seconds. (HTTP-date values fall back to backoff.)
pub fn parse_retry_after(headers: &HeaderMap) -> Option<u64> {
    headers
        .get(RETRY_AFTER)?
        .to_str()
        .ok()?
        .trim()
        .parse::<u64>()
        .ok()
}

/// Turn a status and body into the JSON result or an `ApiError`.
pub fn parse_response(
    status: StatusCode,
    body: &str,
    retry_after: Option<u64>,
) -> Result<serde_json::Value, ApiError> {
    if status.is_success() {
        if body.trim().is_empty() {
            return Ok(serde_json::Value::Null);
        }
        return serde_json::from_str(body).map_err(ApiError::Json);
    }

    let message = serde_json::from_str::<serde_json::Value>(body)
        .ok()
        .and_then(|v| {
            ["message", "error", "errors", "error_message"]
                .iter()
                .find_map(|k| v.get(*k).filter(|x| !x.is_null()).cloned())
        })
        .map(|v| match v {
            serde_json::Value::String(s) => s,
            other => other.to_string(),
        })
        .filter(|m| !m.is_empty())
        .unwrap_or_else(|| {
            let trimmed = body.trim();
            if trimmed.is_empty() {
                status
                    .canonical_reason()
                    .unwrap_or("Unknown error")
                    .to_string()
            } else {
                trimmed.chars().take(500).collect()
            }
        });

    Err(ApiError::Api {
        status: status.as_u16(),
        message,
        retry_after,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backoff_grows_and_is_capped() {
        let base = Duration::from_millis(100);
        let max = Duration::from_secs(1);
        for attempt in 0..10 {
            let d = backoff_delay(attempt, base, max);
            let ceiling = (base * 2u32.pow(attempt.min(16))).min(max);
            assert!(d >= ceiling / 2 && d <= ceiling, "attempt {attempt}: {d:?}");
        }
    }

    #[test]
    fn parses_error_messages() {
        let err = parse_response(
            StatusCode::UNPROCESSABLE_ENTITY,
            r#"{"error": "bad field"}"#,
            None,
        )
        .unwrap_err();
        assert_eq!(err.message(), "bad field");
        assert_eq!(err.code(), "422");

        let err = parse_response(StatusCode::BAD_GATEWAY, "", None).unwrap_err();
        assert_eq!(err.message(), "Bad Gateway");

        let err = parse_response(StatusCode::TOO_MANY_REQUESTS, "slow", Some(7)).unwrap_err();
        assert!(matches!(
            err,
            ApiError::Api {
                status: 429,
                retry_after: Some(7),
                ..
            }
        ));
    }

    #[test]
    fn empty_success_body_is_null() {
        assert_eq!(
            parse_response(StatusCode::NO_CONTENT, "", None).unwrap(),
            serde_json::Value::Null
        );
    }

    #[test]
    fn retry_after_parsing() {
        let mut h = HeaderMap::new();
        assert_eq!(parse_retry_after(&h), None);
        h.insert(RETRY_AFTER, "12".parse().unwrap());
        assert_eq!(parse_retry_after(&h), Some(12));
        h.insert(
            RETRY_AFTER,
            "Wed, 21 Oct 2015 07:28:00 GMT".parse().unwrap(),
        );
        assert_eq!(parse_retry_after(&h), None);
    }
}
