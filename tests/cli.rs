//! End-to-end tests: run the `apollo` binary against a mock Apollo API.

use std::process::{Command, Stdio};

use serde_json::{json, Value};
use wiremock::matchers::{body_json, header, method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

/// Run the binary with a test key against `base_url`; returns
/// (exit code, parsed stdout JSON, stderr).
fn apollo_at(base_url: &str, args: &[&str]) -> (i32, Value, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_apollo"))
        .args(args)
        .env("APOLLO_API_KEY", "test_key_0123456789")
        .env("APOLLO_CONFIG", "/nonexistent/apollo-test-config.json")
        .env("APOLLO_BASE_URL", base_url)
        .env_remove("APOLLO_TIMEOUT")
        .env_remove("APOLLO_MAX_RETRIES")
        .stdin(Stdio::null())
        .output()
        .expect("run apollo");
    (
        output.status.code().unwrap_or(-1),
        serde_json::from_slice(&output.stdout).unwrap_or(Value::Null),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

/// No server: an unroutable base URL, so any accidental call fails fast.
fn apollo(args: &[&str]) -> (i32, Value, String) {
    apollo_at("http://127.0.0.1:9", args)
}

/// Run against the mock server without blocking its runtime.
async fn run(server: &MockServer, args: &[&str]) -> (i32, Value, String) {
    let uri = server.uri();
    let args: Vec<String> = args.iter().map(|s| s.to_string()).collect();
    tokio::task::spawn_blocking(move || {
        let refs: Vec<&str> = args.iter().map(String::as_str).collect();
        apollo_at(&uri, &refs)
    })
    .await
    .unwrap()
}

#[tokio::test]
async fn success_envelope_and_api_key_header() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/contacts"))
        .and(header("X-Api-Key", "test_key_0123456789"))
        .and(body_json(json!({"first_name": "Ada"})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"contact": {"id": "c1"}})))
        .expect(1)
        .mount(&server)
        .await;

    let (code, out, _) = run(
        &server,
        &["contacts", "create", "--data", r#"{"first_name":"Ada"}"#],
    )
    .await;
    assert_eq!(code, 0);
    assert_eq!(out["success"], true);
    assert_eq!(out["data"]["contact"]["id"], "c1");
}

#[tokio::test]
async fn rate_limit_retries_honouring_retry_after() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/auth/health"))
        .respond_with(ResponseTemplate::new(429).insert_header("Retry-After", "1"))
        .up_to_n_times(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/auth/health"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"is_logged_in": true})))
        .mount(&server)
        .await;

    let started = std::time::Instant::now();
    let (code, out, stderr) = run(&server, &["misc", "health"]).await;
    assert_eq!(code, 0, "{stderr}");
    assert_eq!(out["data"]["is_logged_in"], true);
    assert!(started.elapsed() >= std::time::Duration::from_secs(1));
    assert!(stderr.contains("HTTP 429"), "{stderr}");
}

#[tokio::test]
async fn rate_limit_exhausted_exits_5() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/people/match"))
        .respond_with(
            ResponseTemplate::new(429)
                .insert_header("Retry-After", "3600")
                .set_body_json(json!({"message": "hourly limit"})),
        )
        .expect(1) // Retry-After beyond the 60s cap: fail fast, no retry.
        .mount(&server)
        .await;

    let (code, out, _) = run(
        &server,
        &[
            "exec",
            "enrichment.people",
            "--data",
            r#"{"email":"a@b.co"}"#,
        ],
    )
    .await;
    assert_eq!(code, 5);
    assert_eq!(out["success"], false);
    assert_eq!(out["error"]["code"], "429");
    assert_eq!(out["error"]["message"], "hourly limit");
    assert_eq!(out["error"]["retry_after"], 3600);
}

#[tokio::test]
async fn server_errors_retry_reads_but_not_writes() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/contact_stages"))
        .respond_with(ResponseTemplate::new(503))
        .up_to_n_times(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/contact_stages"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"contact_stages": []})))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/contacts"))
        .respond_with(ResponseTemplate::new(503))
        .expect(1)
        .mount(&server)
        .await;

    let (code, _, stderr) = run(&server, &["contacts", "stages"]).await;
    assert_eq!(code, 0, "{stderr}");

    let (code, out, _) = run(&server, &["exec", "contacts.create", "--data", "{}"]).await;
    assert_eq!(code, 1);
    assert_eq!(out["error"]["code"], "503");
}

#[tokio::test]
async fn http_status_exit_codes() {
    let server = MockServer::start().await;
    Mock::given(path("/contacts/missing"))
        .respond_with(ResponseTemplate::new(404).set_body_json(json!({"error": "not found"})))
        .mount(&server)
        .await;
    Mock::given(path("/users/search"))
        .respond_with(ResponseTemplate::new(401).set_body_json(json!({"error": "bad key"})))
        .mount(&server)
        .await;

    let (code, out, _) = run(&server, &["contacts", "get", "--id", "missing"]).await;
    assert_eq!(code, 4);
    assert_eq!(out["error"]["code"], "404");

    let (code, out, _) = run(&server, &["misc", "users"]).await;
    assert_eq!(code, 3);
    assert!(out["error"]["hint"].as_str().unwrap().contains("API key"));
}

#[tokio::test]
async fn get_filters_become_query_params() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/phone_calls/search"))
        .and(query_param("q_keywords", "demo"))
        .and(query_param("user_ids[]", "u1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"phone_calls": []})))
        .expect(1)
        .mount(&server)
        .await;

    let (code, _, stderr) = run(
        &server,
        &[
            "calls",
            "search",
            "--data",
            r#"{"q_keywords":"demo","user_ids":["u1"]}"#,
        ],
    )
    .await;
    assert_eq!(code, 0, "{stderr}");
}

#[tokio::test]
async fn all_follows_pages_and_merges() {
    let server = MockServer::start().await;
    for page in 1..=3u64 {
        Mock::given(method("POST"))
            .and(path("/contacts/search"))
            .and(body_json(json!({"per_page": 1, "page": page})))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "contacts": [{"id": format!("c{page}")}],
                "pagination": {"page": page, "per_page": 1, "total_entries": 3, "total_pages": 3}
            })))
            .expect(1)
            .mount(&server)
            .await;
    }

    let (code, out, stderr) = run(
        &server,
        &["contacts", "search", "--data", r#"{"per_page":1}"#, "--all"],
    )
    .await;
    assert_eq!(code, 0, "{stderr}");
    let ids: Vec<&str> = out["data"]["contacts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, ["c1", "c2", "c3"]);
    assert_eq!(out["data"]["cli_pagination"]["pages_fetched"], 3);
    assert_eq!(out["data"]["cli_pagination"]["truncated"], false);
}

#[tokio::test]
async fn max_pages_truncates() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/accounts/search"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "accounts": [{"id": "a"}],
            "pagination": {"total_pages": 50}
        })))
        .expect(2)
        .mount(&server)
        .await;

    let (code, out, _) = run(
        &server,
        &["accounts", "search", "--all", "--max-pages", "2"],
    )
    .await;
    assert_eq!(code, 0);
    assert_eq!(out["data"]["accounts"].as_array().unwrap().len(), 2);
    assert_eq!(out["data"]["cli_pagination"]["truncated"], true);
}

#[test]
fn dry_run_needs_no_key_and_sends_nothing() {
    let output = Command::new(env!("CARGO_BIN_EXE_apollo"))
        .args([
            "exec",
            "enrichment.people-bulk",
            "--data",
            r#"{"details":[{"email":"a@b.co"}]}"#,
            "--dry-run",
        ])
        .env_remove("APOLLO_API_KEY")
        .env("APOLLO_CONFIG", "/nonexistent/apollo-test-config.json")
        .env("APOLLO_BASE_URL", "http://127.0.0.1:9")
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0));
    let out: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(out["data"]["dry_run"], true);
    assert_eq!(out["data"]["credit_consuming"], true);
    assert_eq!(out["data"]["request"]["method"], "POST");
    assert_eq!(
        out["data"]["request"]["url"],
        "http://127.0.0.1:9/people/bulk_match"
    );
    assert_eq!(out["data"]["request"]["headers"]["X-Api-Key"], "<redacted>");
}

#[test]
fn usage_and_config_errors() {
    let (code, out, _) = apollo(&["exec", "contacts.get"]);
    assert_eq!(code, 2);
    assert_eq!(out["error"]["code"], "invalid_input");

    let (code, _, _) = apollo(&["exec", "contacts.create", "--data", "{oops"]);
    assert_eq!(code, 2);

    let output = Command::new(env!("CARGO_BIN_EXE_apollo"))
        .args(["misc", "health"])
        .env_remove("APOLLO_API_KEY")
        .env("APOLLO_CONFIG", "/nonexistent/apollo-test-config.json")
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(3));

    // clap usage errors also exit 2.
    let (code, _, _) = apollo(&["contacts", "get"]);
    assert_eq!(code, 2);
}

#[test]
fn network_failure_exits_6() {
    let (code, out, _) = apollo(&["--max-retries", "0", "misc", "health"]);
    assert_eq!(code, 6);
    assert_eq!(out["error"]["code"], "request_error");
}

#[test]
fn completions_generate() {
    let output = Command::new(env!("CARGO_BIN_EXE_apollo"))
        .args(["completions", "bash"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&output.stdout).contains("apollo"));
}
