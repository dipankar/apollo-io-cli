use crate::api::{print_error, print_success, ApiError, ApolloClient};
use crate::cli::docs::{format_operation_json, get_operations_by_category, ALL_OPERATIONS};
use crate::cli::input::read_json_input;

/// All available operations for the exec command
pub const OPERATIONS: &[(&str, &str, &str)] = &[
    // Enrichment
    ("enrichment.people", "POST /people/match", "Enrich data for a single person"),
    ("enrichment.people-bulk", "POST /people/bulk_match", "Enrich data for multiple people"),
    ("enrichment.organization", "GET /organizations/enrich", "Enrich data for a single organization"),
    ("enrichment.organization-bulk", "POST /organizations/bulk_enrich", "Enrich data for multiple organizations"),

    // Search
    ("search.people", "POST /mixed_people/search", "Search for people (consumes credits)"),
    ("search.people-api", "POST /mixed_people/api_search", "Search for people (credit-free, master key)"),
    ("search.organizations", "POST /mixed_companies/search", "Search for organizations"),
    ("search.job-postings", "GET /organizations/{id}/job_postings", "Get job postings for an organization"),
    ("search.organization-info", "GET /organizations/{id}", "Get complete organization info"),
    ("search.news", "POST /news_articles/search", "Search for news articles"),

    // Contacts
    ("contacts.create", "POST /contacts", "Create a new contact"),
    ("contacts.get", "GET /contacts/{id}", "Get a contact by ID"),
    ("contacts.update", "PATCH /contacts/{id}", "Update a contact"),
    ("contacts.search", "POST /contacts/search", "Search for contacts"),
    ("contacts.bulk-create", "POST /contacts/bulk_create", "Bulk create contacts"),
    ("contacts.bulk-update", "POST /contacts/bulk_update", "Bulk update contacts"),
    ("contacts.bulk-stage-update", "POST /contacts/bulk_stage_update", "Update stage for multiple contacts"),
    ("contacts.bulk-owner-update", "POST /contacts/bulk_owner_update", "Update owner for multiple contacts"),
    ("contacts.stages", "GET /contact_stages", "List all contact stages"),

    // Accounts
    ("accounts.create", "POST /accounts", "Create a new account"),
    ("accounts.get", "GET /accounts/{id}", "Get an account by ID"),
    ("accounts.update", "PATCH /accounts/{id}", "Update an account"),
    ("accounts.search", "POST /accounts/search", "Search for accounts"),
    ("accounts.bulk-create", "POST /accounts/bulk_create", "Bulk create accounts"),
    ("accounts.bulk-update", "POST /accounts/bulk_update", "Bulk update accounts"),
    ("accounts.bulk-owner-update", "POST /accounts/bulk_owner_update", "Update owner for multiple accounts"),
    ("accounts.stages", "GET /account_stages", "List all account stages"),

    // Deals
    ("deals.create", "POST /opportunities", "Create a new deal"),
    ("deals.list", "POST /opportunities/search", "List all deals"),
    ("deals.get", "GET /opportunities/{id}", "Get a deal by ID"),
    ("deals.update", "PATCH /opportunities/{id}", "Update a deal"),
    ("deals.stages", "GET /opportunity_stages", "List all deal stages"),

    // Sequences
    ("sequences.search", "POST /emailer_campaigns/search", "Search for sequences"),
    ("sequences.activate", "POST /emailer_campaigns/{id}/approve", "Activate a sequence"),
    ("sequences.add-contacts", "POST /emailer_campaigns/{id}/add_contact_ids", "Add contacts to a sequence"),
    ("sequences.update-status", "POST /emailer_campaigns/remove_or_stop_contact_ids", "Remove/stop contacts in a sequence"),
    ("sequences.emails", "GET /emailer_messages/search", "Search for outreach emails"),
    ("sequences.email-stats", "GET /emailer_messages/{id}/activities", "Get email statistics"),

    // Tasks (Note: Apollo only has bulk_create, tasks.create wraps single task)
    ("tasks.create", "POST /tasks/bulk_create", "Create a new task (via bulk endpoint)"),
    ("tasks.bulk-create", "POST /tasks/bulk_create", "Bulk create tasks"),
    ("tasks.search", "POST /tasks/search", "Search for tasks"),

    // Calls (Apollo uses /phone_calls)
    ("calls.create", "POST /phone_calls", "Create a call record"),
    ("calls.search", "GET /phone_calls/search", "Search for calls"),
    ("calls.update", "PUT /phone_calls/{id}", "Update a call record"),

    // Miscellaneous
    ("misc.health", "GET /auth/health", "Test API key validity"),
    ("misc.usage", "POST /usage_stats/api_usage_stats", "View API usage stats and rate limits"),
    ("misc.users", "GET /users/search", "List all users"),
    ("misc.email-accounts", "GET /email_accounts", "List email accounts"),
    ("misc.lists", "GET /labels", "List all labels/lists"),
    ("misc.custom-fields", "GET /fields", "List all custom fields"),
    ("misc.create-custom-field", "POST /fields", "Create a custom field"),
    ("misc.fields", "GET /fields", "List all available fields"),
];

pub fn print_operations(verbose: bool, category: Option<&str>) {
    let operations = if let Some(cat) = category {
        get_operations_by_category(cat)
    } else {
        ALL_OPERATIONS.to_vec()
    };

    let ops: Vec<serde_json::Value> = if verbose {
        operations
            .iter()
            .map(|doc| format_operation_json(doc))
            .collect()
    } else {
        operations
            .iter()
            .map(|doc| {
                serde_json::json!({
                    "operation": doc.operation,
                    "endpoint": doc.endpoint,
                    "description": doc.description
                })
            })
            .collect()
    };

    print_success(serde_json::json!({
        "operations": ops,
        "count": ops.len()
    }));
}

pub async fn execute_operation(operation: &str, data: Option<&str>, id: Option<&str>) {
    let result = execute_operation_inner(operation, data, id).await;
    match result {
        Ok(response) => print_success(response),
        Err(e) => print_error(e),
    }
}

fn is_valid_operation(operation: &str) -> bool {
    OPERATIONS.iter().any(|(name, _, _)| *name == operation)
}

async fn execute_operation_inner(
    operation: &str,
    data: Option<&str>,
    id: Option<&str>,
) -> Result<serde_json::Value, ApiError> {
    // Validate operation name before checking API key
    if !is_valid_operation(operation) {
        return Err(ApiError::InvalidInput(format!(
            "Unknown operation: '{}'. Use 'apollo operations' to list available operations.",
            operation
        )));
    }

    let client = ApolloClient::new()?;
    let json_data = read_json_input(data)?;

    match operation {
        // Enrichment
        "enrichment.people" => client.raw_post("/people/match", &json_data).await,
        "enrichment.people-bulk" => client.raw_post("/people/bulk_match", &json_data).await,
        "enrichment.organization" => {
            let domain = json_data
                .get("domain")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            client.raw_get(&format!("/organizations/enrich?domain={}", domain)).await
        }
        "enrichment.organization-bulk" => {
            client.raw_post("/organizations/bulk_enrich", &json_data).await
        }

        // Search
        "search.people" => client.raw_post("/mixed_people/search", &json_data).await,
        "search.people-api" => client.raw_post("/mixed_people/api_search", &json_data).await,
        "search.organizations" => client.raw_post("/mixed_companies/search", &json_data).await,
        "search.job-postings" => {
            let org_id = require_id(id, "search.job-postings")?;
            client.raw_get(&format!("/organizations/{}/job_postings", org_id)).await
        }
        "search.organization-info" => {
            let org_id = require_id(id, "search.organization-info")?;
            client.raw_get(&format!("/organizations/{}", org_id)).await
        }
        "search.news" => client.raw_post("/news_articles/search", &json_data).await,

        // Contacts
        "contacts.create" => client.raw_post("/contacts", &json_data).await,
        "contacts.get" => {
            let contact_id = require_id(id, "contacts.get")?;
            client.raw_get(&format!("/contacts/{}", contact_id)).await
        }
        "contacts.update" => {
            let contact_id = require_id(id, "contacts.update")?;
            client.raw_patch(&format!("/contacts/{}", contact_id), &json_data).await
        }
        "contacts.search" => client.raw_post("/contacts/search", &json_data).await,
        "contacts.bulk-create" => client.raw_post("/contacts/bulk_create", &json_data).await,
        "contacts.bulk-update" => client.raw_post("/contacts/bulk_update", &json_data).await,
        "contacts.bulk-stage-update" => {
            client.raw_post("/contacts/bulk_stage_update", &json_data).await
        }
        "contacts.bulk-owner-update" => {
            client.raw_post("/contacts/bulk_owner_update", &json_data).await
        }
        "contacts.stages" => client.raw_get("/contact_stages").await,

        // Accounts
        "accounts.create" => client.raw_post("/accounts", &json_data).await,
        "accounts.get" => {
            let account_id = require_id(id, "accounts.get")?;
            client.raw_get(&format!("/accounts/{}", account_id)).await
        }
        "accounts.update" => {
            let account_id = require_id(id, "accounts.update")?;
            client.raw_patch(&format!("/accounts/{}", account_id), &json_data).await
        }
        "accounts.search" => client.raw_post("/accounts/search", &json_data).await,
        "accounts.bulk-create" => client.raw_post("/accounts/bulk_create", &json_data).await,
        "accounts.bulk-update" => client.raw_post("/accounts/bulk_update", &json_data).await,
        "accounts.bulk-owner-update" => {
            client.raw_post("/accounts/bulk_owner_update", &json_data).await
        }
        "accounts.stages" => client.raw_get("/account_stages").await,

        // Deals (Apollo uses /opportunities for deals)
        "deals.create" => client.raw_post("/opportunities", &json_data).await,
        "deals.list" => client.raw_post("/opportunities/search", &json_data).await,
        "deals.get" => {
            let deal_id = require_id(id, "deals.get")?;
            client.raw_get(&format!("/opportunities/{}", deal_id)).await
        }
        "deals.update" => {
            let deal_id = require_id(id, "deals.update")?;
            client.raw_patch(&format!("/opportunities/{}", deal_id), &json_data).await
        }
        "deals.stages" => client.raw_get("/opportunity_stages").await,

        // Sequences
        "sequences.search" => client.raw_post("/emailer_campaigns/search", &json_data).await,
        "sequences.activate" => {
            let sequence_id = require_id(id, "sequences.activate")?;
            client.raw_post(&format!("/emailer_campaigns/{}/approve", sequence_id), &json_data).await
        }
        "sequences.add-contacts" => {
            let sequence_id = require_id(id, "sequences.add-contacts")?;
            client.raw_post(&format!("/emailer_campaigns/{}/add_contact_ids", sequence_id), &json_data).await
        }
        "sequences.update-status" => {
            client.raw_post("/emailer_campaigns/remove_or_stop_contact_ids", &json_data).await
        }
        "sequences.emails" => client.raw_get("/emailer_messages/search").await,
        "sequences.email-stats" => {
            let email_id = require_id(id, "sequences.email-stats")?;
            client.raw_get(&format!("/emailer_messages/{}/activities", email_id)).await
        }

        // Tasks (Apollo only has bulk_create endpoint)
        "tasks.create" => {
            // Wrap single task in tasks array for bulk_create endpoint
            let wrapped = serde_json::json!({"tasks": [json_data]});
            client.raw_post("/tasks/bulk_create", &wrapped).await
        }
        "tasks.bulk-create" => client.raw_post("/tasks/bulk_create", &json_data).await,
        "tasks.search" => client.raw_post("/tasks/search", &json_data).await,

        // Calls (Apollo uses /phone_calls)
        "calls.create" => client.raw_post("/phone_calls", &json_data).await,
        "calls.search" => client.raw_get("/phone_calls/search").await,
        "calls.update" => {
            let call_id = require_id(id, "calls.update")?;
            client.raw_put(&format!("/phone_calls/{}", call_id), &json_data).await
        }

        // Miscellaneous
        "misc.health" => client.raw_get("/auth/health").await,
        "misc.usage" => client.raw_post("/usage_stats/api_usage_stats", &json_data).await,
        "misc.users" => client.raw_get("/users/search").await,
        "misc.email-accounts" => client.raw_get("/email_accounts").await,
        "misc.lists" => client.raw_get("/labels").await,
        "misc.custom-fields" => client.raw_get("/fields").await,
        "misc.create-custom-field" => {
            client.raw_post("/fields", &json_data).await
        }
        "misc.fields" => client.raw_get("/fields").await,

        _ => Err(ApiError::InvalidInput(format!(
            "Unknown operation: '{}'. Use 'apollo operations' to list available operations.",
            operation
        ))),
    }
}

fn require_id<'a>(id: Option<&'a str>, operation: &str) -> Result<&'a str, ApiError> {
    id.ok_or_else(|| {
        ApiError::InvalidInput(format!(
            "Operation '{}' requires --id parameter",
            operation
        ))
    })
}
