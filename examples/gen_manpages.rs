//! Generate man pages for the Apollo CLI
//!
//! Run with: cargo run --example gen_manpages
//!
//! This will generate man pages in the ./man directory.

use clap::CommandFactory;
use clap_mangen::Man;
use std::fs;
use std::path::Path;

// Import the CLI definition from the main crate
// Note: This requires the apollo crate to be built first
fn main() -> std::io::Result<()> {
    let out_dir = Path::new("man");
    fs::create_dir_all(out_dir)?;

    // We need to manually build the command since we can't easily import
    // the Cli struct from the library in a build script
    let cmd = build_cli_command();

    // Generate main man page
    let man = Man::new(cmd.clone());
    let mut buffer: Vec<u8> = Default::default();
    man.render(&mut buffer)?;
    fs::write(out_dir.join("apollo.1"), buffer)?;
    println!("Generated man/apollo.1");

    // Generate man pages for subcommands
    for subcommand in cmd.get_subcommands() {
        let name = subcommand.get_name();
        let man = Man::new(subcommand.clone());
        let mut buffer: Vec<u8> = Default::default();
        man.render(&mut buffer)?;
        fs::write(out_dir.join(format!("apollo-{}.1", name)), buffer)?;
        println!("Generated man/apollo-{}.1", name);
    }

    println!("\nMan pages generated in ./man/");
    println!("Install with: sudo cp man/*.1 /usr/local/share/man/man1/");

    Ok(())
}

fn build_cli_command() -> clap::Command {
    clap::Command::new("apollo")
        .version(env!("CARGO_PKG_VERSION"))
        .author("Apollo.io CLI Contributors")
        .about("Agent-friendly CLI for Apollo.io APIs")
        .long_about(
            "Apollo.io CLI - Agent-friendly interface for Apollo.io APIs\n\n\
             An unofficial command-line interface for the Apollo.io sales intelligence\n\
             platform. Supports 52 API operations for enrichment, search,\n\
             contact management, deal tracking, and more.\n\n\
             AUTHENTICATION:\n    \
             Set the APOLLO_API_KEY environment variable with your API key.\n    \
             Get your key from: https://app.apollo.io/ > Settings > Integrations > API\n\n\
             QUICK START:\n    \
             apollo operations              # List all available operations\n    \
             apollo docs <operation>        # Show detailed parameter docs\n    \
             apollo exec <operation> --data '{...}'  # Execute any operation\n\n\
             RATE LIMITS:\n    \
             Free plan: 50 requests/minute, 600/day\n    \
             Paid plans: 200 requests/minute, 2000/day\n\n\
             For more information: https://docs.apollo.io/"
        )
        .subcommand(
            clap::Command::new("exec")
                .about("Execute any API operation (agent-friendly interface)")
                .long_about(
                    "Execute any Apollo.io API operation by name.\n\n\
                     Operations follow the pattern: {category}.{action}\n\n\
                     EXAMPLES:\n    \
                     apollo exec enrichment.people --data '{\"email\": \"test@example.com\"}'\n    \
                     apollo exec contacts.create --data '{\"first_name\": \"John\"}'\n    \
                     echo '{}' | apollo exec deals.list"
                )
                .arg(clap::Arg::new("operation").required(true).help("Operation to execute"))
                .arg(clap::Arg::new("data").short('d').long("data").help("JSON data"))
                .arg(clap::Arg::new("id").long("id").help("Path parameter ID")),
        )
        .subcommand(
            clap::Command::new("operations")
                .about("List all available operations")
                .arg(clap::Arg::new("verbose").short('v').long("verbose").action(clap::ArgAction::SetTrue))
                .arg(clap::Arg::new("category").short('c').long("category")),
        )
        .subcommand(
            clap::Command::new("docs")
                .about("Show detailed documentation for an operation")
                .arg(clap::Arg::new("operation").required(true))
                .arg(clap::Arg::new("format").long("format").default_value("text")),
        )
        .subcommand(
            clap::Command::new("schema")
                .about("Output JSON Schema for an operation's input")
                .arg(clap::Arg::new("operation").required(true)),
        )
        .subcommand(build_enrichment_subcommand())
        .subcommand(build_search_subcommand())
        .subcommand(build_contacts_subcommand())
        .subcommand(build_accounts_subcommand())
        .subcommand(build_deals_subcommand())
        .subcommand(build_sequences_subcommand())
        .subcommand(build_tasks_subcommand())
        .subcommand(build_calls_subcommand())
        .subcommand(build_misc_subcommand())
}

fn build_enrichment_subcommand() -> clap::Command {
    clap::Command::new("enrichment")
        .about("Enrichment endpoints - Enrich people and organization data")
        .long_about(
            "Use enrichment to add Apollo's data to records you already have.\n\
             Provide identifiers (email, domain, LinkedIn URL) and get back\n\
             detailed information including job titles, company info, and more.\n\n\
             CREDIT USAGE: Enrichment operations consume API credits."
        )
        .subcommand(clap::Command::new("people").about("Enrich data for a single person"))
        .subcommand(clap::Command::new("people-bulk").about("Enrich data for multiple people (up to 10)"))
        .subcommand(clap::Command::new("organization").about("Enrich data for a single organization"))
        .subcommand(clap::Command::new("organization-bulk").about("Enrich data for multiple organizations"))
}

fn build_search_subcommand() -> clap::Command {
    clap::Command::new("search")
        .about("Search endpoints - Search Apollo's database of 210M+ contacts")
        .long_about(
            "Find new prospects in Apollo's database using filters like\n\
             job title, location, company size, industry, and more.\n\n\
             CREDIT USAGE: search.people consumes credits.\n\
             TIP: Use search.people-api for credit-free prospecting (requires master key)."
        )
        .subcommand(clap::Command::new("people").about("Search for people (consumes credits)"))
        .subcommand(clap::Command::new("people-api").about("Search for people (credit-free, master key required)"))
        .subcommand(clap::Command::new("organizations").about("Search for organizations"))
        .subcommand(clap::Command::new("job-postings").about("Get job postings for an organization"))
        .subcommand(clap::Command::new("organization-info").about("Get complete organization info"))
        .subcommand(clap::Command::new("news").about("Search for news articles"))
}

fn build_contacts_subcommand() -> clap::Command {
    clap::Command::new("contacts")
        .about("Contact management endpoints")
        .subcommand(clap::Command::new("create").about("Create a new contact"))
        .subcommand(clap::Command::new("get").about("Get a contact by ID"))
        .subcommand(clap::Command::new("update").about("Update an existing contact"))
        .subcommand(clap::Command::new("search").about("Search for contacts"))
        .subcommand(clap::Command::new("bulk-create").about("Bulk create contacts"))
        .subcommand(clap::Command::new("bulk-update").about("Bulk update contacts"))
        .subcommand(clap::Command::new("bulk-stage-update").about("Update stage for multiple contacts"))
        .subcommand(clap::Command::new("bulk-owner-update").about("Update owner for multiple contacts"))
        .subcommand(clap::Command::new("stages").about("List all contact stages"))
}

fn build_accounts_subcommand() -> clap::Command {
    clap::Command::new("accounts")
        .about("Account management endpoints")
        .subcommand(clap::Command::new("create").about("Create a new account"))
        .subcommand(clap::Command::new("get").about("Get an account by ID"))
        .subcommand(clap::Command::new("update").about("Update an existing account"))
        .subcommand(clap::Command::new("search").about("Search for accounts"))
        .subcommand(clap::Command::new("bulk-create").about("Bulk create accounts"))
        .subcommand(clap::Command::new("bulk-update").about("Bulk update accounts"))
        .subcommand(clap::Command::new("bulk-owner-update").about("Update owner for multiple accounts"))
        .subcommand(clap::Command::new("stages").about("List all account stages"))
}

fn build_deals_subcommand() -> clap::Command {
    clap::Command::new("deals")
        .about("Deal management endpoints (Apollo uses 'opportunities' internally)")
        .subcommand(clap::Command::new("create").about("Create a new deal"))
        .subcommand(clap::Command::new("list").about("List all deals"))
        .subcommand(clap::Command::new("get").about("Get a deal by ID"))
        .subcommand(clap::Command::new("update").about("Update an existing deal"))
        .subcommand(clap::Command::new("stages").about("List all deal stages"))
}

fn build_sequences_subcommand() -> clap::Command {
    clap::Command::new("sequences")
        .about("Sequence management endpoints")
        .subcommand(clap::Command::new("search").about("Search for sequences"))
        .subcommand(clap::Command::new("activate").about("Activate a sequence"))
        .subcommand(clap::Command::new("add-contacts").about("Add contacts to a sequence"))
        .subcommand(clap::Command::new("update-status").about("Update contact status in a sequence"))
        .subcommand(clap::Command::new("emails").about("Search for outreach emails"))
        .subcommand(clap::Command::new("email-stats").about("Get email statistics"))
}

fn build_tasks_subcommand() -> clap::Command {
    clap::Command::new("tasks")
        .about("Task management endpoints")
        .subcommand(clap::Command::new("create").about("Create a new task"))
        .subcommand(clap::Command::new("bulk-create").about("Bulk create tasks"))
        .subcommand(clap::Command::new("search").about("Search for tasks"))
}

fn build_calls_subcommand() -> clap::Command {
    clap::Command::new("calls")
        .about("Call record endpoints")
        .subcommand(clap::Command::new("create").about("Create a call record"))
        .subcommand(clap::Command::new("search").about("Search for calls"))
        .subcommand(clap::Command::new("update").about("Update a call record"))
}

fn build_misc_subcommand() -> clap::Command {
    clap::Command::new("misc")
        .about("Miscellaneous endpoints (users, email accounts, etc.)")
        .subcommand(clap::Command::new("health").about("Test API key validity"))
        .subcommand(clap::Command::new("usage").about("View API usage stats and rate limits"))
        .subcommand(clap::Command::new("users").about("List all users"))
        .subcommand(clap::Command::new("email-accounts").about("List email accounts"))
        .subcommand(clap::Command::new("lists").about("List all labels/lists"))
        .subcommand(clap::Command::new("custom-fields").about("List all custom fields"))
        .subcommand(clap::Command::new("create-custom-field").about("Create a custom field"))
        .subcommand(clap::Command::new("fields").about("List all available fields"))
}
