mod api;
mod cli;
mod config;
mod models;

use std::io::{IsTerminal, Read};
use std::process::ExitCode;
use std::time::Duration;

use clap::{CommandFactory, Parser};

use api::{exit, print_error, print_success, ApiError, ClientOptions};
use cli::commands::*;
use cli::docs::{
    format_operation_json, format_operation_text, generate_json_schema, get_operation_doc,
};
use cli::exec::{self, ExecOptions};

#[tokio::main]
async fn main() -> ExitCode {
    let cli = Cli::parse();
    let opts = exec_options(&cli.global);

    let result = dispatch(cli.command, &opts).await;
    let code = match result {
        Ok(Some(value)) => {
            print_success(value);
            exit::OK
        }
        Ok(None) => exit::OK,
        Err(err) => print_error(&err),
    };
    ExitCode::from(code as u8)
}

fn exec_options(global: &GlobalArgs) -> ExecOptions {
    ExecOptions {
        dry_run: global.dry_run,
        all: global.all,
        max_pages: global.max_pages,
        client: ClientOptions {
            timeout: Duration::from_secs(global.timeout.max(1)),
            max_retries: global.max_retries,
            ..ClientOptions::default()
        },
    }
}

/// An API call described by a subcommand: operation, `--data`, `--id`, and
/// whether a missing `--data` may be read from stdin.
struct Call {
    operation: &'static str,
    data: Option<String>,
    id: Option<String>,
    allow_stdin: bool,
}

fn call(operation: &'static str, data: Option<String>) -> Call {
    Call {
        operation,
        data,
        id: None,
        allow_stdin: true,
    }
}

fn call_id(operation: &'static str, id: String, data: Option<String>) -> Call {
    Call {
        operation,
        data,
        id: Some(id),
        allow_stdin: true,
    }
}

/// Subcommands that take no JSON input never read stdin.
fn bare(operation: &'static str) -> Call {
    Call {
        operation,
        data: None,
        id: None,
        allow_stdin: false,
    }
}

fn bare_id(operation: &'static str, id: String) -> Call {
    Call {
        operation,
        data: None,
        id: Some(id),
        allow_stdin: false,
    }
}

/// Returns `Ok(Some(data))` to print in the success envelope, `Ok(None)` when
/// the command already wrote its own output.
async fn dispatch(
    command: Commands,
    opts: &ExecOptions,
) -> Result<Option<serde_json::Value>, ApiError> {
    let call = match command {
        Commands::Exec {
            operation,
            data,
            id,
        } => {
            return exec::run(&operation, data.as_deref(), id.as_deref(), true, opts)
                .await
                .map(Some);
        }
        Commands::Operations { verbose, category } => {
            return Ok(Some(exec::list_operations(verbose, category.as_deref())));
        }
        Commands::Docs { operation, format } => {
            let doc = exec::lookup(&operation)?;
            if format == "json" {
                return Ok(Some(format_operation_json(doc)));
            }
            print!("{}", format_operation_text(doc));
            return Ok(None);
        }
        Commands::Schema { operation } => {
            let doc =
                get_operation_doc(&operation).ok_or_else(|| exec::unknown_operation(&operation))?;
            return Ok(Some(generate_json_schema(doc)));
        }
        Commands::Completions { shell } => {
            clap_complete::generate(shell, &mut Cli::command(), "apollo", &mut std::io::stdout());
            return Ok(None);
        }
        Commands::Auth(cmd) => return handle_auth(cmd, opts).await.map(Some),

        Commands::Enrichment(cmd) => match cmd {
            EnrichmentCommands::People { data } => call("enrichment.people", data),
            EnrichmentCommands::PeopleBulk { data } => call("enrichment.people-bulk", data),
            EnrichmentCommands::Organization { domain, data } => {
                let doc = exec::lookup("enrichment.organization")?;
                // --domain alone is complete input; only fall back to stdin without it.
                let mut input = exec::load_input(doc, data.as_deref(), domain.is_none())?;
                if let (Some(domain), Some(fields)) = (domain, input.as_object_mut()) {
                    fields.insert("domain".to_string(), domain.into());
                }
                return exec::run_with_input(doc, input, None, opts).await.map(Some);
            }
            EnrichmentCommands::OrganizationBulk { data } => {
                call("enrichment.organization-bulk", data)
            }
        },
        Commands::Search(cmd) => match cmd {
            SearchCommands::People { data } => call("search.people", data),
            SearchCommands::PeopleApi { data } => call("search.people-api", data),
            SearchCommands::Organizations { data } => call("search.organizations", data),
            SearchCommands::JobPostings { id } => bare_id("search.job-postings", id),
            SearchCommands::OrganizationInfo { id } => bare_id("search.organization-info", id),
            SearchCommands::News { data } => call("search.news", data),
        },
        Commands::Contacts(cmd) => match cmd {
            ContactsCommands::Create { data } => call("contacts.create", data),
            ContactsCommands::Get { id } => bare_id("contacts.get", id),
            ContactsCommands::Update { id, data } => call_id("contacts.update", id, data),
            ContactsCommands::Search { data } => call("contacts.search", data),
            ContactsCommands::BulkCreate { data } => call("contacts.bulk-create", data),
            ContactsCommands::BulkUpdate { data } => call("contacts.bulk-update", data),
            ContactsCommands::BulkStageUpdate { data } => call("contacts.bulk-stage-update", data),
            ContactsCommands::BulkOwnerUpdate { data } => call("contacts.bulk-owner-update", data),
            ContactsCommands::Stages => bare("contacts.stages"),
        },
        Commands::Accounts(cmd) => match cmd {
            AccountsCommands::Create { data } => call("accounts.create", data),
            AccountsCommands::Get { id } => bare_id("accounts.get", id),
            AccountsCommands::Update { id, data } => call_id("accounts.update", id, data),
            AccountsCommands::Search { data } => call("accounts.search", data),
            AccountsCommands::BulkCreate { data } => call("accounts.bulk-create", data),
            AccountsCommands::BulkUpdate { data } => call("accounts.bulk-update", data),
            AccountsCommands::BulkOwnerUpdate { data } => call("accounts.bulk-owner-update", data),
            AccountsCommands::Stages => bare("accounts.stages"),
        },
        Commands::Deals(cmd) => match cmd {
            DealsCommands::Create { data } => call("deals.create", data),
            DealsCommands::List { data } => call("deals.list", data),
            DealsCommands::Get { id } => bare_id("deals.get", id),
            DealsCommands::Update { id, data } => call_id("deals.update", id, data),
            DealsCommands::Stages => bare("deals.stages"),
        },
        Commands::Sequences(cmd) => match cmd {
            SequencesCommands::Search { data } => call("sequences.search", data),
            SequencesCommands::Activate { id } => bare_id("sequences.activate", id),
            SequencesCommands::AddContacts { id, data } => {
                call_id("sequences.add-contacts", id, data)
            }
            SequencesCommands::UpdateStatus { data } => call("sequences.update-status", data),
            SequencesCommands::Emails { data } => call("sequences.emails", data),
            SequencesCommands::EmailStats { id } => bare_id("sequences.email-stats", id),
        },
        Commands::Tasks(cmd) => match cmd {
            TasksCommands::Create { data } => call("tasks.create", data),
            TasksCommands::BulkCreate { data } => call("tasks.bulk-create", data),
            TasksCommands::Search { data } => call("tasks.search", data),
        },
        Commands::Calls(cmd) => match cmd {
            CallsCommands::Create { data } => call("calls.create", data),
            CallsCommands::Search { data } => call("calls.search", data),
            CallsCommands::Update { id, data } => call_id("calls.update", id, data),
        },
        Commands::Misc(cmd) => match cmd {
            MiscCommands::Health => bare("misc.health"),
            MiscCommands::Usage => bare("misc.usage"),
            MiscCommands::Users => bare("misc.users"),
            MiscCommands::EmailAccounts => bare("misc.email-accounts"),
            MiscCommands::Lists => bare("misc.lists"),
            MiscCommands::CustomFields => bare("misc.custom-fields"),
            MiscCommands::CreateCustomField { data } => call("misc.create-custom-field", data),
            MiscCommands::Fields => bare("misc.fields"),
        },
    };

    exec::run(
        call.operation,
        call.data.as_deref(),
        call.id.as_deref(),
        call.allow_stdin,
        opts,
    )
    .await
    .map(Some)
}

async fn handle_auth(cmd: AuthCommands, opts: &ExecOptions) -> Result<serde_json::Value, ApiError> {
    match cmd {
        AuthCommands::Status { check } => {
            let (key, source) = config::resolve_api_key().map_err(ApiError::Config)?;
            let mut status = serde_json::json!({
                "authenticated": true,
                "source": source.describe(),
                "api_key": config::redact(&key),
                "base_url": config::base_url(),
            });
            if check {
                let health_opts = ExecOptions {
                    all: false,
                    ..opts.clone()
                };
                let health = exec::run("misc.health", None, None, false, &health_opts).await?;
                status["health"] = health;
            }
            Ok(status)
        }
        AuthCommands::Login { api_key } => {
            let key = match api_key {
                Some(k) => k,
                None if !std::io::stdin().is_terminal() => {
                    let mut buf = String::new();
                    std::io::stdin().read_to_string(&mut buf).map_err(|e| {
                        ApiError::InvalidInput(format!("Failed to read stdin: {}", e))
                    })?;
                    buf
                }
                None => return Err(ApiError::InvalidInput(
                    "Provide the key with --api-key or on stdin: echo \"$KEY\" | apollo auth login"
                        .to_string(),
                )),
            };
            let key = key.trim();
            if key.is_empty() {
                return Err(ApiError::InvalidInput("API key is empty".to_string()));
            }
            let path = config::config_path().ok_or_else(|| {
                ApiError::Config(
                    "Cannot determine a config directory; set APOLLO_CONFIG".to_string(),
                )
            })?;
            if opts.dry_run {
                return Ok(serde_json::json!({
                    "dry_run": true,
                    "would_write": path.display().to_string(),
                    "api_key": config::redact(key),
                }));
            }
            config::save_api_key(&path, key).map_err(ApiError::Config)?;
            Ok(serde_json::json!({
                "saved": path.display().to_string(),
                "api_key": config::redact(key),
                "note": format!("{} still takes precedence when set", config::ENV_API_KEY),
            }))
        }
        AuthCommands::Logout => {
            let path = config::config_path().ok_or_else(|| {
                ApiError::Config(
                    "Cannot determine a config directory; set APOLLO_CONFIG".to_string(),
                )
            })?;
            let removed = match std::fs::remove_file(&path) {
                Ok(()) => true,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => false,
                Err(e) => {
                    return Err(ApiError::Config(format!(
                        "Cannot remove {}: {}",
                        path.display(),
                        e
                    )))
                }
            };
            Ok(serde_json::json!({ "removed": removed, "path": path.display().to_string() }))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cli_definition_is_valid() {
        Cli::command().debug_assert();
    }

    #[test]
    fn global_flags_parse_after_subcommand() {
        let cli = Cli::try_parse_from([
            "apollo",
            "exec",
            "contacts.create",
            "--data",
            "{}",
            "--dry-run",
            "--max-retries",
            "0",
        ])
        .unwrap();
        assert!(cli.global.dry_run);
        assert_eq!(cli.global.max_retries, 0);
        assert_eq!(cli.global.max_pages, 10);
    }

    #[test]
    fn every_subcommand_operation_exists() {
        // Each grouped subcommand maps onto a registry operation.
        for group in Cli::command().get_subcommands() {
            for sub in group.get_subcommands() {
                let op = format!("{}.{}", group.get_name(), sub.get_name());
                if group.get_name() == "auth" || sub.get_name() == "help" {
                    continue;
                }
                assert!(get_operation_doc(&op).is_some(), "no operation for {op}");
            }
        }
    }
}
