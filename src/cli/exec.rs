//! Operation execution shared by `apollo exec` and the grouped subcommands.
//!
//! Every operation is described once, in [`crate::cli::docs::ALL_OPERATIONS`]
//! (method, endpoint, parameters). This module turns an operation plus its JSON
//! input into an HTTP request, then either prints it (`--dry-run`) or sends it
//! with retries and optional pagination (`--all`).

use reqwest::{Method, Url};
use serde_json::{Map, Value};

use crate::api::{ApiError, ApolloClient, ClientOptions, PreparedRequest, RetryMode};
use crate::cli::docs::{
    format_operation_json, get_operation_doc, get_operations_by_category, is_paginated, op_kind,
    OpKind, OperationDoc, ALL_OPERATIONS,
};
use crate::cli::input::read_json_input;
use crate::config;

fn retry_mode(kind: OpKind) -> RetryMode {
    match kind {
        OpKind::Read => RetryMode::Idempotent,
        OpKind::Credit | OpKind::Write => RetryMode::RejectedOnly,
    }
}

/// Options shared by every API call (global CLI flags).
#[derive(Debug, Clone, Default)]
pub struct ExecOptions {
    pub dry_run: bool,
    pub all: bool,
    pub max_pages: u32,
    pub client: ClientOptions,
}

pub fn unknown_operation(operation: &str) -> ApiError {
    ApiError::InvalidInput(format!(
        "Unknown operation: '{}'. Use 'apollo operations' to list available operations.",
        operation
    ))
}

pub fn lookup(operation: &str) -> Result<&'static OperationDoc, ApiError> {
    get_operation_doc(operation).ok_or_else(|| unknown_operation(operation))
}

/// Read the operation's JSON input. Stdin is read implicitly only for
/// operations that take parameters, so `apollo exec contacts.get --id X`
/// never blocks waiting on an inherited stdin pipe.
pub fn load_input(
    doc: &OperationDoc,
    data: Option<&str>,
    allow_stdin: bool,
) -> Result<Value, ApiError> {
    read_json_input(data, allow_stdin && !doc.parameters.is_empty())
}

/// Run an operation from raw CLI arguments.
pub async fn run(
    operation: &str,
    data: Option<&str>,
    id: Option<&str>,
    allow_stdin: bool,
    opts: &ExecOptions,
) -> Result<Value, ApiError> {
    let doc = lookup(operation)?;
    let input = load_input(doc, data, allow_stdin)?;
    run_with_input(doc, input, id, opts).await
}

/// Run an operation with already-parsed input.
pub async fn run_with_input(
    doc: &'static OperationDoc,
    input: Value,
    id: Option<&str>,
    opts: &ExecOptions,
) -> Result<Value, ApiError> {
    if opts.all && !is_paginated(doc) {
        return Err(ApiError::InvalidInput(format!(
            "Operation '{}' is not paginated; --all applies only to operations with a 'page' parameter.",
            doc.operation
        )));
    }

    let base_url = config::base_url();
    let request = build_request(&base_url, doc, &input, id)?;
    let kind = op_kind(doc);

    if opts.dry_run {
        return Ok(serde_json::json!({
            "dry_run": true,
            "operation": doc.operation,
            "credit_consuming": kind == OpKind::Credit,
            "mutating": kind == OpKind::Write,
            "paginate_all": opts.all,
            "request": request.describe(),
        }));
    }

    let (api_key, _) = config::resolve_api_key().map_err(ApiError::Config)?;
    let client = ApolloClient::new(api_key, opts.client.clone())?;
    let mode = retry_mode(kind);

    if opts.all {
        fetch_all(
            &client,
            &base_url,
            doc,
            input,
            id,
            mode,
            opts.max_pages.max(1),
        )
        .await
    } else {
        client.send(&request, mode).await
    }
}

/// Build the HTTP request for an operation.
///
/// GET operations send the input object as query parameters (arrays as
/// `key[]=v`); other methods send it as the JSON body.
pub fn build_request(
    base_url: &str,
    doc: &OperationDoc,
    input: &Value,
    id: Option<&str>,
) -> Result<PreparedRequest, ApiError> {
    let id = match (doc.requires_id, id) {
        (true, Some(id)) if !id.trim().is_empty() => Some(id.trim()),
        (true, _) => {
            return Err(ApiError::InvalidInput(format!(
                "Operation '{}' requires --id parameter",
                doc.operation
            )))
        }
        (false, _) => None,
    };

    let Value::Object(fields) = input else {
        return Err(ApiError::InvalidInput(format!(
            "Input for '{}' must be a JSON object, got: {}",
            doc.operation, input
        )));
    };

    if doc.operation == "enrichment.organization"
        && fields
            .get("domain")
            .and_then(Value::as_str)
            .map_or(true, |d| d.trim().is_empty())
    {
        return Err(ApiError::InvalidInput(
            "Operation 'enrichment.organization' requires a domain (--domain or {\"domain\": \"...\"})".to_string(),
        ));
    }

    let method = Method::from_bytes(doc.method.as_bytes())
        .map_err(|_| ApiError::InvalidInput(format!("Bad method for '{}'", doc.operation)))?;
    let path = doc
        .endpoint
        .split_once(' ')
        .map_or(doc.endpoint, |(_, p)| p);

    let mut url = Url::parse(base_url)
        .map_err(|e| ApiError::Config(format!("Invalid base URL '{}': {}", base_url, e)))?;
    {
        let mut segments = url
            .path_segments_mut()
            .map_err(|_| ApiError::Config(format!("Invalid base URL '{}'", base_url)))?;
        segments.pop_if_empty();
        for segment in path.split('/').filter(|s| !s.is_empty()) {
            // `push` percent-encodes, so an ID cannot alter the path.
            segments.push(if segment == "{id}" {
                id.unwrap_or_default()
            } else {
                segment
            });
        }
    }

    let body = if method == Method::GET {
        let mut pairs = Vec::new();
        for (key, value) in fields {
            flatten_query(&mut pairs, key, value);
        }
        if !pairs.is_empty() {
            url.query_pairs_mut().extend_pairs(pairs);
        }
        None
    } else if doc.operation == "tasks.create" {
        // Apollo only has a bulk endpoint; wrap the single task.
        Some(serde_json::json!({ "tasks": [input] }))
    } else {
        Some(input.clone())
    };

    Ok(PreparedRequest { method, url, body })
}

/// Flatten JSON into Rails-style query pairs (`a[]=1`, `a[b]=2`).
fn flatten_query(pairs: &mut Vec<(String, String)>, key: &str, value: &Value) {
    match value {
        Value::Null => {}
        Value::String(s) => pairs.push((key.to_string(), s.clone())),
        Value::Array(items) => {
            let key = format!("{}[]", key);
            for item in items {
                flatten_query(pairs, &key, item);
            }
        }
        Value::Object(map) => {
            for (sub, v) in map {
                flatten_query(pairs, &format!("{}[{}]", key, sub), v);
            }
        }
        other => pairs.push((key.to_string(), other.to_string())),
    }
}

/// Follow `page` until the last page, an empty page, or `max_pages`, merging
/// every top-level array field of the responses.
async fn fetch_all(
    client: &ApolloClient,
    base_url: &str,
    doc: &OperationDoc,
    mut input: Value,
    id: Option<&str>,
    mode: RetryMode,
    max_pages: u32,
) -> Result<Value, ApiError> {
    let first_page = input
        .get("page")
        .and_then(Value::as_u64)
        .unwrap_or(1)
        .max(1);
    let mut page = first_page;
    let mut merged: Option<Map<String, Value>> = None;
    let mut pages_fetched = 0u32;

    loop {
        input["page"] = page.into();
        let request = build_request(base_url, doc, &input, id)?;
        let response = client.send(&request, mode).await?;
        let Value::Object(obj) = response else {
            // Not a paginated shape; return what we have.
            return Ok(response);
        };
        pages_fetched += 1;

        let total_pages = obj
            .get("pagination")
            .and_then(|p| p.get("total_pages"))
            .and_then(Value::as_u64);
        let items: usize = obj.values().filter_map(Value::as_array).map(Vec::len).sum();

        merged = Some(match merged {
            None => obj,
            Some(mut acc) => {
                merge_page(&mut acc, obj);
                acc
            }
        });

        let more = items > 0 && total_pages.map_or(true, |t| page < t);
        if !more || pages_fetched >= max_pages {
            let mut acc = merged.unwrap_or_default();
            acc.insert(
                "cli_pagination".to_string(),
                serde_json::json!({
                    "first_page": first_page,
                    "last_page": page,
                    "pages_fetched": pages_fetched,
                    "total_pages": total_pages,
                    "truncated": more,
                }),
            );
            return Ok(Value::Object(acc));
        }
        page += 1;
    }
}

fn merge_page(acc: &mut Map<String, Value>, page: Map<String, Value>) {
    for (key, value) in page {
        match (acc.get_mut(&key), value) {
            (Some(Value::Array(existing)), Value::Array(more)) => existing.extend(more),
            (_, value) => {
                acc.insert(key, value);
            }
        }
    }
}

/// `apollo operations`: list operations as JSON.
pub fn list_operations(verbose: bool, category: Option<&str>) -> Value {
    let operations = match category {
        Some(cat) => get_operations_by_category(cat),
        None => ALL_OPERATIONS.to_vec(),
    };

    let ops: Vec<Value> = operations
        .iter()
        .map(|doc| {
            if verbose {
                format_operation_json(doc)
            } else {
                serde_json::json!({
                    "operation": doc.operation,
                    "endpoint": doc.endpoint,
                    "description": doc.description,
                    "credit_consuming": op_kind(doc) == OpKind::Credit,
                    "mutating": op_kind(doc) == OpKind::Write,
                })
            }
        })
        .collect();

    serde_json::json!({ "operations": ops, "count": ops.len() })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const BASE: &str = "https://api.apollo.io/api/v1";

    fn req(op: &str, input: Value, id: Option<&str>) -> Result<PreparedRequest, ApiError> {
        build_request(BASE, lookup(op).unwrap(), &input, id)
    }

    #[test]
    fn every_operation_builds_a_request() {
        for doc in ALL_OPERATIONS {
            let input = if doc.operation == "enrichment.organization" {
                json!({"domain": "example.com"})
            } else {
                json!({})
            };
            let r = build_request(BASE, doc, &input, Some("abc")).unwrap();
            assert_eq!(r.method.as_str(), doc.method, "{}", doc.operation);
            let path = doc
                .endpoint
                .split_once(' ')
                .unwrap()
                .1
                .replace("{id}", "abc");
            assert_eq!(
                r.url.path(),
                format!("/api/v1{}", path),
                "{}",
                doc.operation
            );
        }
        assert_eq!(ALL_OPERATIONS.len(), 52);
    }

    #[test]
    fn post_sends_body() {
        let r = req("search.people", json!({"q_keywords": "cto"}), None).unwrap();
        assert_eq!(r.method, Method::POST);
        assert_eq!(
            r.url.as_str(),
            "https://api.apollo.io/api/v1/mixed_people/search"
        );
        assert_eq!(r.body, Some(json!({"q_keywords": "cto"})));
    }

    #[test]
    fn get_sends_query_with_encoding() {
        let r = req(
            "enrichment.organization",
            json!({"domain": "a b&c.com"}),
            None,
        )
        .unwrap();
        assert_eq!(r.body, None);
        assert_eq!(r.url.query(), Some("domain=a+b%26c.com"));

        let r = req(
            "calls.search",
            json!({"user_ids": ["u1", "u2"], "page": 2}),
            None,
        )
        .unwrap();
        let q = r.url.query().unwrap();
        assert!(q.contains("user_ids%5B%5D=u1&user_ids%5B%5D=u2"), "{q}");
        assert!(q.contains("page=2"), "{q}");

        let r = req("misc.health", json!({}), None).unwrap();
        assert_eq!(r.url.query(), None);
    }

    #[test]
    fn id_is_required_and_encoded() {
        let err = req("contacts.get", json!({}), None).unwrap_err();
        assert_eq!(err.exit_code(), 2);
        assert!(err.message().contains("--id"));

        let r = req("contacts.get", json!({}), Some("../accounts/x")).unwrap();
        assert_eq!(r.url.path(), "/api/v1/contacts/..%2Faccounts%2Fx");
    }

    #[test]
    fn organization_enrichment_requires_domain() {
        assert!(req("enrichment.organization", json!({}), None).is_err());
        assert!(req("enrichment.organization", json!({"domain": " "}), None).is_err());
    }

    #[test]
    fn tasks_create_wraps_single_task() {
        let r = req("tasks.create", json!({"type": "call"}), None).unwrap();
        assert_eq!(r.body, Some(json!({"tasks": [{"type": "call"}]})));
    }

    #[test]
    fn non_object_input_rejected() {
        let err = req("contacts.create", json!([1, 2]), None).unwrap_err();
        assert_eq!(err.code(), "invalid_input");
    }

    #[test]
    fn classification() {
        let kind = |op| op_kind(lookup(op).unwrap());
        assert_eq!(kind("enrichment.people"), OpKind::Credit);
        assert_eq!(kind("search.people"), OpKind::Credit);
        assert_eq!(kind("search.people-api"), OpKind::Read);
        assert_eq!(kind("contacts.search"), OpKind::Read);
        assert_eq!(kind("contacts.get"), OpKind::Read);
        assert_eq!(kind("misc.usage"), OpKind::Read);
        assert_eq!(kind("contacts.create"), OpKind::Write);
        assert_eq!(kind("sequences.activate"), OpKind::Write);
        assert_eq!(kind("calls.update"), OpKind::Write);
        // Every non-GET POST that is not explicitly read-only or credit is a write.
        for doc in ALL_OPERATIONS {
            if doc.method != "GET" && doc.operation.contains("create") {
                assert_eq!(op_kind(doc), OpKind::Write, "{}", doc.operation);
            }
        }
    }

    #[test]
    fn merge_concatenates_arrays() {
        let mut acc = json!({"people": [1], "pagination": {"page": 1}})
            .as_object()
            .unwrap()
            .clone();
        let next = json!({"people": [2, 3], "pagination": {"page": 2}})
            .as_object()
            .unwrap()
            .clone();
        merge_page(&mut acc, next);
        assert_eq!(acc["people"], json!([1, 2, 3]));
        assert_eq!(acc["pagination"]["page"], 2);
    }
}
