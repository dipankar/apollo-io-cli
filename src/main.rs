mod api;
mod cli;
mod config;
mod models;

use clap::Parser;

use api::{print_error, print_success, ApiError, ApolloClient};
use cli::commands::*;
use cli::{execute_operation, format_operation_json, format_operation_text, generate_json_schema, get_operation_doc, read_json_input};

#[tokio::main]
async fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Exec { operation, data, id } => {
            execute_operation(&operation, data.as_deref(), id.as_deref()).await;
        }

        Commands::Operations { verbose, category } => {
            cli::exec::print_operations(verbose, category.as_deref());
        }

        Commands::Docs { operation, format } => {
            handle_docs(&operation, &format);
        }

        Commands::Schema { operation } => {
            handle_schema(&operation);
        }

        // Enrichment commands
        Commands::Enrichment(cmd) => handle_enrichment(cmd).await,

        // Search commands
        Commands::Search(cmd) => handle_search(cmd).await,

        // Contacts commands
        Commands::Contacts(cmd) => handle_contacts(cmd).await,

        // Accounts commands
        Commands::Accounts(cmd) => handle_accounts(cmd).await,

        // Deals commands
        Commands::Deals(cmd) => handle_deals(cmd).await,

        // Sequences commands
        Commands::Sequences(cmd) => handle_sequences(cmd).await,

        // Tasks commands
        Commands::Tasks(cmd) => handle_tasks(cmd).await,

        // Calls commands
        Commands::Calls(cmd) => handle_calls(cmd).await,

        // Miscellaneous commands
        Commands::Misc(cmd) => handle_misc(cmd).await,
    }
}

async fn handle_enrichment(cmd: EnrichmentCommands) {
    let result = handle_enrichment_inner(cmd).await;
    match result {
        Ok(response) => print_success(response),
        Err(e) => print_error(e),
    }
}

async fn handle_enrichment_inner(cmd: EnrichmentCommands) -> Result<serde_json::Value, ApiError> {
    let client = ApolloClient::new()?;

    match cmd {
        EnrichmentCommands::People { data } => {
            let json_data = read_json_input(data.as_deref())?;
            client.raw_post("/people/match", &json_data).await
        }
        EnrichmentCommands::PeopleBulk { data } => {
            let json_data = read_json_input(data.as_deref())?;
            client.raw_post("/people/bulk_match", &json_data).await
        }
        EnrichmentCommands::Organization { domain, data } => {
            let json_data = read_json_input(data.as_deref())?;
            let domain = domain
                .or_else(|| json_data.get("domain").and_then(|v| v.as_str()).map(String::from))
                .unwrap_or_default();
            client
                .raw_get(&format!("/organizations/enrich?domain={}", domain))
                .await
        }
        EnrichmentCommands::OrganizationBulk { data } => {
            let json_data = read_json_input(data.as_deref())?;
            client.raw_post("/organizations/bulk_enrich", &json_data).await
        }
    }
}

async fn handle_search(cmd: SearchCommands) {
    let result = handle_search_inner(cmd).await;
    match result {
        Ok(response) => print_success(response),
        Err(e) => print_error(e),
    }
}

async fn handle_search_inner(cmd: SearchCommands) -> Result<serde_json::Value, ApiError> {
    let client = ApolloClient::new()?;

    match cmd {
        SearchCommands::People { data } => {
            let json_data = read_json_input(data.as_deref())?;
            client.raw_post("/mixed_people/search", &json_data).await
        }
        SearchCommands::PeopleApi { data } => {
            let json_data = read_json_input(data.as_deref())?;
            client.raw_post("/mixed_people/api_search", &json_data).await
        }
        SearchCommands::Organizations { data } => {
            let json_data = read_json_input(data.as_deref())?;
            client.raw_post("/mixed_companies/search", &json_data).await
        }
        SearchCommands::JobPostings { id } => {
            client
                .raw_get(&format!("/organizations/{}/job_postings", id))
                .await
        }
        SearchCommands::OrganizationInfo { id } => {
            client.raw_get(&format!("/organizations/{}", id)).await
        }
        SearchCommands::News { data } => {
            let json_data = read_json_input(data.as_deref())?;
            client.raw_post("/news_articles/search", &json_data).await
        }
    }
}

async fn handle_contacts(cmd: ContactsCommands) {
    let result = handle_contacts_inner(cmd).await;
    match result {
        Ok(response) => print_success(response),
        Err(e) => print_error(e),
    }
}

async fn handle_contacts_inner(cmd: ContactsCommands) -> Result<serde_json::Value, ApiError> {
    let client = ApolloClient::new()?;

    match cmd {
        ContactsCommands::Create { data } => {
            let json_data = read_json_input(data.as_deref())?;
            client.raw_post("/contacts", &json_data).await
        }
        ContactsCommands::Get { id } => client.raw_get(&format!("/contacts/{}", id)).await,
        ContactsCommands::Update { id, data } => {
            let json_data = read_json_input(data.as_deref())?;
            client.raw_patch(&format!("/contacts/{}", id), &json_data).await
        }
        ContactsCommands::Search { data } => {
            let json_data = read_json_input(data.as_deref())?;
            client.raw_post("/contacts/search", &json_data).await
        }
        ContactsCommands::BulkCreate { data } => {
            let json_data = read_json_input(data.as_deref())?;
            client.raw_post("/contacts/bulk_create", &json_data).await
        }
        ContactsCommands::BulkUpdate { data } => {
            let json_data = read_json_input(data.as_deref())?;
            client.raw_post("/contacts/bulk_update", &json_data).await
        }
        ContactsCommands::BulkStageUpdate { data } => {
            let json_data = read_json_input(data.as_deref())?;
            client.raw_post("/contacts/bulk_stage_update", &json_data).await
        }
        ContactsCommands::BulkOwnerUpdate { data } => {
            let json_data = read_json_input(data.as_deref())?;
            client.raw_post("/contacts/bulk_owner_update", &json_data).await
        }
        ContactsCommands::Stages => client.raw_get("/contact_stages").await,
    }
}

async fn handle_accounts(cmd: AccountsCommands) {
    let result = handle_accounts_inner(cmd).await;
    match result {
        Ok(response) => print_success(response),
        Err(e) => print_error(e),
    }
}

async fn handle_accounts_inner(cmd: AccountsCommands) -> Result<serde_json::Value, ApiError> {
    let client = ApolloClient::new()?;

    match cmd {
        AccountsCommands::Create { data } => {
            let json_data = read_json_input(data.as_deref())?;
            client.raw_post("/accounts", &json_data).await
        }
        AccountsCommands::Get { id } => client.raw_get(&format!("/accounts/{}", id)).await,
        AccountsCommands::Update { id, data } => {
            let json_data = read_json_input(data.as_deref())?;
            client.raw_patch(&format!("/accounts/{}", id), &json_data).await
        }
        AccountsCommands::Search { data } => {
            let json_data = read_json_input(data.as_deref())?;
            client.raw_post("/accounts/search", &json_data).await
        }
        AccountsCommands::BulkCreate { data } => {
            let json_data = read_json_input(data.as_deref())?;
            client.raw_post("/accounts/bulk_create", &json_data).await
        }
        AccountsCommands::BulkUpdate { data } => {
            let json_data = read_json_input(data.as_deref())?;
            client.raw_post("/accounts/bulk_update", &json_data).await
        }
        AccountsCommands::BulkOwnerUpdate { data } => {
            let json_data = read_json_input(data.as_deref())?;
            client.raw_post("/accounts/bulk_owner_update", &json_data).await
        }
        AccountsCommands::Stages => client.raw_get("/account_stages").await,
    }
}

async fn handle_deals(cmd: DealsCommands) {
    let result = handle_deals_inner(cmd).await;
    match result {
        Ok(response) => print_success(response),
        Err(e) => print_error(e),
    }
}

async fn handle_deals_inner(cmd: DealsCommands) -> Result<serde_json::Value, ApiError> {
    let client = ApolloClient::new()?;

    // Apollo uses /opportunities internally for deals
    match cmd {
        DealsCommands::Create { data } => {
            let json_data = read_json_input(data.as_deref())?;
            client.raw_post("/opportunities", &json_data).await
        }
        DealsCommands::List { data } => {
            let json_data = read_json_input(data.as_deref())?;
            client.raw_post("/opportunities/search", &json_data).await
        }
        DealsCommands::Get { id } => client.raw_get(&format!("/opportunities/{}", id)).await,
        DealsCommands::Update { id, data } => {
            let json_data = read_json_input(data.as_deref())?;
            client.raw_patch(&format!("/opportunities/{}", id), &json_data).await
        }
        DealsCommands::Stages => client.raw_get("/opportunity_stages").await,
    }
}

async fn handle_sequences(cmd: SequencesCommands) {
    let result = handle_sequences_inner(cmd).await;
    match result {
        Ok(response) => print_success(response),
        Err(e) => print_error(e),
    }
}

async fn handle_sequences_inner(cmd: SequencesCommands) -> Result<serde_json::Value, ApiError> {
    let client = ApolloClient::new()?;

    match cmd {
        SequencesCommands::Search { data } => {
            let json_data = read_json_input(data.as_deref())?;
            client.raw_post("/emailer_campaigns/search", &json_data).await
        }
        SequencesCommands::Activate { id } => {
            client
                .raw_post(&format!("/emailer_campaigns/{}/approve", id), &serde_json::json!({}))
                .await
        }
        SequencesCommands::AddContacts { id, data } => {
            let json_data = read_json_input(data.as_deref())?;
            client
                .raw_post(&format!("/emailer_campaigns/{}/add_contact_ids", id), &json_data)
                .await
        }
        SequencesCommands::UpdateStatus { data } => {
            let json_data = read_json_input(data.as_deref())?;
            client
                .raw_post("/emailer_campaigns/remove_or_stop_contact_ids", &json_data)
                .await
        }
        SequencesCommands::Emails { data } => {
            let _json_data = read_json_input(data.as_deref())?;
            client.raw_get("/emailer_messages/search").await
        }
        SequencesCommands::EmailStats { id } => {
            client
                .raw_get(&format!("/emailer_messages/{}/activities", id))
                .await
        }
    }
}

async fn handle_tasks(cmd: TasksCommands) {
    let result = handle_tasks_inner(cmd).await;
    match result {
        Ok(response) => print_success(response),
        Err(e) => print_error(e),
    }
}

async fn handle_tasks_inner(cmd: TasksCommands) -> Result<serde_json::Value, ApiError> {
    let client = ApolloClient::new()?;

    // Apollo only has bulk_create endpoint for tasks
    match cmd {
        TasksCommands::Create { data } => {
            let json_data = read_json_input(data.as_deref())?;
            // Wrap single task in array for bulk_create
            let wrapped = serde_json::json!({"tasks": [json_data]});
            client.raw_post("/tasks/bulk_create", &wrapped).await
        }
        TasksCommands::BulkCreate { data } => {
            let json_data = read_json_input(data.as_deref())?;
            client.raw_post("/tasks/bulk_create", &json_data).await
        }
        TasksCommands::Search { data } => {
            let json_data = read_json_input(data.as_deref())?;
            client.raw_post("/tasks/search", &json_data).await
        }
    }
}

async fn handle_calls(cmd: CallsCommands) {
    let result = handle_calls_inner(cmd).await;
    match result {
        Ok(response) => print_success(response),
        Err(e) => print_error(e),
    }
}

async fn handle_calls_inner(cmd: CallsCommands) -> Result<serde_json::Value, ApiError> {
    let client = ApolloClient::new()?;

    // Apollo uses /phone_calls for call records
    match cmd {
        CallsCommands::Create { data } => {
            let json_data = read_json_input(data.as_deref())?;
            client.raw_post("/phone_calls", &json_data).await
        }
        CallsCommands::Search { data } => {
            let _json_data = read_json_input(data.as_deref())?;
            client.raw_get("/phone_calls/search").await
        }
        CallsCommands::Update { id, data } => {
            let json_data = read_json_input(data.as_deref())?;
            client.raw_put(&format!("/phone_calls/{}", id), &json_data).await
        }
    }
}

async fn handle_misc(cmd: MiscCommands) {
    let result = handle_misc_inner(cmd).await;
    match result {
        Ok(response) => print_success(response),
        Err(e) => print_error(e),
    }
}

async fn handle_misc_inner(cmd: MiscCommands) -> Result<serde_json::Value, ApiError> {
    let client = ApolloClient::new()?;

    match cmd {
        MiscCommands::Health => client.raw_get("/auth/health").await,
        MiscCommands::Usage => client.raw_post("/usage_stats/api_usage_stats", &serde_json::json!({})).await,
        MiscCommands::Users => client.raw_get("/users/search").await,
        MiscCommands::EmailAccounts => client.raw_get("/email_accounts").await,
        MiscCommands::Lists => client.raw_get("/labels").await,
        MiscCommands::CustomFields => client.raw_get("/fields").await,
        MiscCommands::CreateCustomField { data } => {
            let json_data = read_json_input(data.as_deref())?;
            client.raw_post("/fields", &json_data).await
        }
        MiscCommands::Fields => client.raw_get("/fields").await,
    }
}

fn handle_docs(operation: &str, format: &str) {
    match get_operation_doc(operation) {
        Some(doc) => {
            if format == "json" {
                let json = format_operation_json(doc);
                print_success(json);
            } else {
                // Text format - print directly to stdout
                print!("{}", format_operation_text(doc));
            }
        }
        None => {
            print_error(ApiError::InvalidInput(format!(
                "Unknown operation: '{}'. Use 'apollo operations' to list available operations.",
                operation
            )));
        }
    }
}

fn handle_schema(operation: &str) {
    match get_operation_doc(operation) {
        Some(doc) => {
            let schema = generate_json_schema(doc);
            print_success(schema);
        }
        None => {
            print_error(ApiError::InvalidInput(format!(
                "Unknown operation: '{}'. Use 'apollo operations' to list available operations.",
                operation
            )));
        }
    }
}
