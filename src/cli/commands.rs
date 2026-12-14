use clap::{Args, Parser, Subcommand};
use clap_complete::Shell;

/// Apollo.io CLI - Agent-friendly interface for Apollo.io APIs
///
/// An unofficial command-line interface for the Apollo.io sales intelligence
/// platform. Supports 52 API operations for enrichment, search,
/// contact management, deal tracking, and more.
///
/// AUTHENTICATION:
///   Set the APOLLO_API_KEY environment variable, or run 'apollo auth login'.
///   Get your key from: https://app.apollo.io/ > Settings > Integrations > API
///
/// QUICK START:
///   apollo operations              # List all available operations
///   apollo docs <operation>        # Show detailed parameter docs
///   apollo exec <operation> --data '{...}'  # Execute any operation
///
/// RATE LIMITS:
///   Free plan: 50 requests/minute, 600/day
///   Paid plans: 200 requests/minute, 2000/day
///
/// All commands output JSON on stdout. Errors are also returned as JSON and
/// set a non-zero exit code: 1 API/general, 2 usage, 3 auth/config,
/// 4 not found, 5 rate limited, 6 network/timeout.
///
/// For more information: https://docs.apollo.io/
#[derive(Parser, Debug)]
#[command(name = "apollo")]
#[command(version, about, long_about = None)]
#[command(after_help = "EXAMPLES:\n  \
    apollo exec search.people --data '{\"q_keywords\": \"CEO\"}'\n  \
    apollo enrichment people --data '{\"email\": \"john@example.com\"}'\n  \
    apollo contacts create --data '{\"first_name\": \"John\", \"email\": \"j@co.com\"}'\n  \
    echo '{\"q_keywords\": \"tech\"}' | apollo search organizations\n\n\
    For detailed docs: apollo docs <operation>")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,

    #[command(flatten)]
    pub global: GlobalArgs,
}

/// Flags accepted by every API command.
#[derive(Args, Debug, Clone)]
pub struct GlobalArgs {
    /// Print the HTTP request that would be sent (API key redacted) and exit
    /// without calling Apollo. No API key or credits needed.
    #[arg(long, global = true)]
    pub dry_run: bool,

    /// Request timeout in seconds
    #[arg(
        long,
        global = true,
        env = "APOLLO_TIMEOUT",
        default_value_t = 60,
        value_name = "SECS"
    )]
    pub timeout: u64,

    /// Retries for rate limits (429) and transient failures; 0 disables
    #[arg(
        long,
        global = true,
        env = "APOLLO_MAX_RETRIES",
        default_value_t = 3,
        value_name = "N"
    )]
    pub max_retries: u32,

    /// Fetch every page of a paginated search (follows `page` until the last page)
    #[arg(long, global = true)]
    pub all: bool,

    /// Upper bound on pages fetched by --all
    #[arg(long, global = true, default_value_t = 10, value_name = "N")]
    pub max_pages: u32,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Execute any API operation (agent-friendly interface)
    ///
    /// Operations follow the pattern: {category}.{action}
    ///
    /// Examples:
    ///   apollo exec enrichment.people --data '{"email": "test@example.com"}'
    ///   apollo exec contacts.create --data '{"first_name": "John"}'
    ///   echo '{}' | apollo exec deals.list
    #[command(after_help = "USAGE TIPS:\n  \
        - Use 'apollo operations' to list all available operations\n  \
        - Use 'apollo docs <operation>' for full parameter documentation\n  \
        - Use 'apollo schema <operation>' for JSON Schema\n  \
        - Data can be piped via stdin: echo '{...}' | apollo exec <operation>")]
    Exec {
        /// Operation to execute (e.g., contacts.create, enrichment.people)
        operation: String,

        /// JSON data for the request body
        #[arg(short, long)]
        data: Option<String>,

        /// Path parameter (for operations requiring an ID)
        #[arg(long)]
        id: Option<String>,
    },

    /// List all available operations
    #[command(after_help = "OUTPUT MODES:\n  \
        Default: JSON list of operations\n  \
        --verbose: Include parameter information\n  \
        --category: Filter by category (enrichment, search, contacts, accounts, deals, sequences, tasks, calls, misc)")]
    Operations {
        /// Include parameter information for each operation
        #[arg(long, short)]
        verbose: bool,

        /// Filter operations by category
        #[arg(long, short)]
        category: Option<String>,
    },

    /// Show detailed documentation for an operation
    ///
    /// Example: apollo docs contacts.create
    #[command(after_help = "OUTPUT FORMATS:\n  \
        --format text: Human-readable documentation (default)\n  \
        --format json: Machine-readable JSON for agents")]
    Docs {
        /// Operation name (e.g., contacts.create, search.people)
        operation: String,

        /// Output format: text (default) or json
        #[arg(long, default_value = "text")]
        format: String,
    },

    /// Output JSON Schema for an operation's input
    ///
    /// Example: apollo schema contacts.create
    #[command(after_help = "The JSON Schema can be used for:\n  \
        - Input validation before API calls\n  \
        - IDE autocomplete integration\n  \
        - Documentation generation")]
    Schema {
        /// Operation name (e.g., contacts.create, search.people)
        operation: String,
    },

    /// Manage and check the stored API key
    #[command(subcommand)]
    Auth(AuthCommands),

    /// Print a shell completion script
    ///
    /// Example: apollo completions bash > ~/.local/share/bash-completion/completions/apollo
    Completions {
        /// Shell to generate completions for
        shell: Shell,
    },

    /// Enrichment endpoints - Enrich people and organization data
    ///
    /// Use enrichment to add Apollo's data to records you already have.
    /// Provide identifiers (email, domain, LinkedIn URL) and get back
    /// detailed information including job titles, company info, and more.
    ///
    /// CREDIT USAGE: Enrichment operations consume API credits.
    #[command(subcommand)]
    Enrichment(EnrichmentCommands),

    /// Search endpoints - Search Apollo's database of 210M+ contacts
    ///
    /// Find new prospects in Apollo's database using filters like
    /// job title, location, company size, industry, and more.
    ///
    /// CREDIT USAGE: search.people consumes credits.
    /// TIP: Use search.people-api for credit-free prospecting (requires master key).
    #[command(subcommand)]
    Search(SearchCommands),

    /// Contact management endpoints - Create, update, and search your contacts
    ///
    /// Manage contacts in your Apollo CRM. Supports individual and bulk
    /// operations for creating, updating, and organizing contacts.
    #[command(subcommand)]
    Contacts(ContactsCommands),

    /// Account management endpoints - Manage companies in your database
    ///
    /// Manage company accounts in your Apollo CRM. Supports individual
    /// and bulk operations for creating, updating, and organizing accounts.
    #[command(subcommand)]
    Accounts(AccountsCommands),

    /// Deal management endpoints (Apollo uses 'opportunities' internally)
    ///
    /// Track sales opportunities and pipeline. Create, update, and list
    /// deals with associated accounts and contacts.
    /// NOTE: Requires master API key.
    #[command(subcommand)]
    Deals(DealsCommands),

    /// Sequence management endpoints - Manage email automation
    ///
    /// Manage email sequences for automated outreach. Add contacts
    /// to sequences, track status, and view email performance.
    /// NOTE: Most operations require master API key.
    #[command(subcommand)]
    Sequences(SequencesCommands),

    /// Task management endpoints - Track sales activities
    ///
    /// Create and track tasks like calls, emails, and to-dos.
    /// NOTE: Requires master API key.
    #[command(subcommand)]
    Tasks(TasksCommands),

    /// Call record endpoints - Log and track calls
    ///
    /// Create, search, and update call records for contact interactions.
    /// NOTE: Requires master API key.
    #[command(subcommand)]
    Calls(CallsCommands),

    /// Miscellaneous endpoints (users, email accounts, usage stats, etc.)
    ///
    /// Administrative endpoints for team management, API usage monitoring,
    /// custom fields, and more.
    #[command(subcommand)]
    Misc(MiscCommands),
}

// ============ Auth Commands ============

#[derive(Subcommand, Debug)]
pub enum AuthCommands {
    /// Show where the API key comes from (key redacted)
    Status {
        /// Also call GET /auth/health to verify the key
        #[arg(long)]
        check: bool,
    },

    /// Save an API key to the config file (written with 0600 permissions)
    ///
    /// Reads the key from --api-key, or from stdin when omitted (keeps it out
    /// of shell history): echo "$KEY" | apollo auth login
    Login {
        /// API key to store
        #[arg(long)]
        api_key: Option<String>,
    },

    /// Delete the stored config file
    Logout,
}

// ============ Enrichment Commands ============

#[derive(Subcommand, Debug)]
pub enum EnrichmentCommands {
    /// Enrich data for a single person
    ///
    /// Example: apollo enrichment people --data '{"email": "test@example.com"}'
    #[command(after_help = "PARAMETERS:\n  \
        email               string   [optional]  Person's email address\n  \
        first_name          string   [optional]  Person's first name\n  \
        last_name           string   [optional]  Person's last name\n  \
        organization_name   string   [optional]  Company name\n  \
        domain              string   [optional]  Company domain\n  \
        linkedin_url        string   [optional]  LinkedIn profile URL\n  \
        reveal_personal_emails  boolean  [optional]  Include personal emails\n  \
        reveal_phone_number     boolean  [optional]  Include phone numbers\n\n\
        NOTE: At least one identifier required (email, name+company, or LinkedIn URL)\n\n\
        For full docs: apollo docs enrichment.people")]
    People {
        #[arg(short, long, help = "JSON object with person identifiers")]
        data: Option<String>,
    },

    /// Enrich data for multiple people (up to 10)
    ///
    /// Example: apollo enrichment people-bulk --data '{"details": [{"email": "a@example.com"}]}'
    #[command(after_help = "PARAMETERS:\n  \
        details             array    [REQUIRED]  Array of person objects (max 10)\n  \
        reveal_personal_emails  boolean  [optional]  Include personal emails\n  \
        reveal_phone_number     boolean  [optional]  Include phone numbers\n\n\
        For full docs: apollo docs enrichment.people-bulk")]
    PeopleBulk {
        #[arg(short, long, help = "JSON object with details array")]
        data: Option<String>,
    },

    /// Enrich data for a single organization
    ///
    /// Example: apollo enrichment organization --domain "example.com"
    #[command(after_help = "PARAMETERS:\n  \
        domain              string   [REQUIRED]  Company domain (e.g., example.com)\n\n\
        For full docs: apollo docs enrichment.organization")]
    Organization {
        /// Domain to look up
        #[arg(long)]
        domain: Option<String>,

        #[arg(short, long, help = "JSON object with domain")]
        data: Option<String>,
    },

    /// Enrich data for multiple organizations
    #[command(after_help = "PARAMETERS:\n  \
        domains             array    [REQUIRED]  Array of domain strings\n\n\
        For full docs: apollo docs enrichment.organization-bulk")]
    OrganizationBulk {
        #[arg(short, long, help = "JSON object with domains array")]
        data: Option<String>,
    },
}

// ============ Search Commands ============

#[derive(Subcommand, Debug)]
pub enum SearchCommands {
    /// Search for people in Apollo database (consumes credits)
    ///
    /// Example: apollo search people --data '{"q_keywords": "engineer", "person_titles": ["CTO"]}'
    #[command(after_help = "PARAMETERS:\n  \
        q_keywords          string   [optional]  Search keywords\n  \
        person_titles       array    [optional]  Job titles (e.g., [\"CTO\"])\n  \
        person_locations    array    [optional]  Locations\n  \
        person_seniorities  array    [optional]  Seniority levels\n  \
        organization_domains array   [optional]  Company domains\n  \
        organization_locations array [optional]  Company locations\n  \
        page                integer  [optional]  Page number (default: 1)\n  \
        per_page            integer  [optional]  Results per page (default: 25)\n\n\
        CREDIT USAGE: This endpoint consumes API credits.\n\
        TIP: Use 'search people-api' for credit-free prospecting.\n\n\
        For full docs: apollo docs search.people")]
    People {
        #[arg(short, long, help = "JSON search criteria")]
        data: Option<String>,
    },

    /// Search for people (API-optimized, credit-free, requires master key)
    ///
    /// Example: apollo search people-api --data '{"q_keywords": "CEO", "per_page": 10}'
    #[command(after_help = "PARAMETERS:\n  \
        q_keywords          string   [optional]  Search keywords\n  \
        person_titles       array    [optional]  Job titles\n  \
        person_locations    array    [optional]  Locations\n  \
        person_seniorities  array    [optional]  Seniority levels\n  \
        organization_domains array   [optional]  Company domains\n  \
        page                integer  [optional]  Page number (default: 1)\n  \
        per_page            integer  [optional]  Results per page (max: 100)\n\n\
        CREDIT-FREE: Does NOT consume API credits.\n\
        REQUIRES: Master API key.\n\
        NOTE: Does NOT return email/phone - use enrichment after.\n\
        LIMIT: 50,000 records (100/page, 500 pages max).\n\n\
        For full docs: apollo docs search.people-api")]
    PeopleApi {
        #[arg(short, long, help = "JSON search criteria")]
        data: Option<String>,
    },

    /// Search for organizations
    ///
    /// Example: apollo search organizations --data '{"q_keywords": "technology"}'
    #[command(after_help = "PARAMETERS:\n  \
        q_keywords          string   [optional]  Search keywords\n  \
        organization_locations array [optional]  Company locations\n  \
        organization_num_employees_ranges array [optional]  Employee ranges\n  \
        organization_industry_tag_ids array [optional]  Industry IDs\n  \
        page                integer  [optional]  Page number\n  \
        per_page            integer  [optional]  Results per page\n\n\
        For full docs: apollo docs search.organizations")]
    Organizations {
        #[arg(short, long, help = "JSON search criteria")]
        data: Option<String>,
    },

    /// Get job postings for an organization
    #[command(after_help = "PARAMETERS:\n  \
        --id                string   [REQUIRED]  Organization ID\n\n\
        For full docs: apollo docs search.job-postings")]
    JobPostings {
        /// Organization ID
        #[arg(long)]
        id: String,
    },

    /// Get complete organization info
    #[command(after_help = "PARAMETERS:\n  \
        --id                string   [REQUIRED]  Organization ID\n\n\
        For full docs: apollo docs search.organization-info")]
    OrganizationInfo {
        /// Organization ID
        #[arg(long)]
        id: String,
    },

    /// Search for news articles
    #[command(after_help = "PARAMETERS:\n  \
        q_keywords          string   [optional]  Search keywords\n  \
        organization_ids    array    [optional]  Filter by organization IDs\n  \
        page                integer  [optional]  Page number\n  \
        per_page            integer  [optional]  Results per page\n\n\
        For full docs: apollo docs search.news")]
    News {
        #[arg(short, long, help = "JSON search criteria")]
        data: Option<String>,
    },
}

// ============ Contacts Commands ============

#[derive(Subcommand, Debug)]
pub enum ContactsCommands {
    /// Create a new contact
    ///
    /// Example: apollo contacts create --data '{"first_name": "John", "last_name": "Doe", "email": "john@example.com"}'
    #[command(after_help = "PARAMETERS:\n  \
        first_name          string   [REQUIRED]  Contact's first name\n  \
        last_name           string   [optional]  Contact's last name\n  \
        email               string   [optional]  Email address\n  \
        title               string   [optional]  Job title\n  \
        organization_name   string   [optional]  Company name\n  \
        account_id          string   [optional]  Associated account ID\n  \
        owner_id            string   [optional]  Owner user ID\n  \
        label_names         array    [optional]  Labels to apply\n\n\
        For full docs: apollo docs contacts.create")]
    Create {
        #[arg(short, long, help = "JSON contact data")]
        data: Option<String>,
    },

    /// Get a contact by ID
    #[command(after_help = "PARAMETERS:\n  \
        --id                string   [REQUIRED]  Contact ID\n\n\
        For full docs: apollo docs contacts.get")]
    Get {
        #[arg(long)]
        id: String,
    },

    /// Update an existing contact
    #[command(after_help = "PARAMETERS:\n  \
        --id                string   [REQUIRED]  Contact ID\n  \
        first_name          string   [optional]  Updated first name\n  \
        last_name           string   [optional]  Updated last name\n  \
        email               string   [optional]  Updated email\n  \
        title               string   [optional]  Updated title\n\n\
        For full docs: apollo docs contacts.update")]
    Update {
        #[arg(long)]
        id: String,

        #[arg(short, long, help = "JSON update data")]
        data: Option<String>,
    },

    /// Search for contacts
    #[command(after_help = "PARAMETERS:\n  \
        q_keywords          string   [optional]  Search keywords\n  \
        contact_stage_ids   array    [optional]  Filter by stage IDs\n  \
        owner_ids           array    [optional]  Filter by owner IDs\n  \
        page                integer  [optional]  Page number\n  \
        per_page            integer  [optional]  Results per page\n\n\
        For full docs: apollo docs contacts.search")]
    Search {
        #[arg(short, long, help = "JSON search criteria")]
        data: Option<String>,
    },

    /// Bulk create contacts
    #[command(after_help = "PARAMETERS:\n  \
        contacts            array    [REQUIRED]  Array of contact objects\n\n\
        For full docs: apollo docs contacts.bulk-create")]
    BulkCreate {
        #[arg(short, long, help = "JSON with contacts array")]
        data: Option<String>,
    },

    /// Bulk update contacts
    #[command(after_help = "PARAMETERS:\n  \
        contacts            array    [REQUIRED]  Array of contact updates with IDs\n\n\
        For full docs: apollo docs contacts.bulk-update")]
    BulkUpdate {
        #[arg(short, long, help = "JSON with contacts array")]
        data: Option<String>,
    },

    /// Update contact stage for multiple contacts
    #[command(after_help = "PARAMETERS:\n  \
        contact_ids         array    [REQUIRED]  Contact IDs to update\n  \
        contact_stage_id    string   [REQUIRED]  New stage ID\n\n\
        For full docs: apollo docs contacts.bulk-stage-update")]
    BulkStageUpdate {
        #[arg(short, long, help = "JSON with contact_ids and contact_stage_id")]
        data: Option<String>,
    },

    /// Update contact owner for multiple contacts
    #[command(after_help = "PARAMETERS:\n  \
        contact_ids         array    [REQUIRED]  Contact IDs to update\n  \
        owner_id            string   [REQUIRED]  New owner user ID\n\n\
        For full docs: apollo docs contacts.bulk-owner-update")]
    BulkOwnerUpdate {
        #[arg(short, long, help = "JSON with contact_ids and owner_id")]
        data: Option<String>,
    },

    /// List all contact stages
    #[command(after_help = "No parameters required.\n\n\
        For full docs: apollo docs contacts.stages")]
    Stages,
}

// ============ Accounts Commands ============

#[derive(Subcommand, Debug)]
pub enum AccountsCommands {
    /// Create a new account
    #[command(after_help = "PARAMETERS:\n  \
        name                string   [REQUIRED]  Account name\n  \
        domain              string   [optional]  Company domain\n  \
        owner_id            string   [optional]  Owner user ID\n\n\
        For full docs: apollo docs accounts.create")]
    Create {
        #[arg(short, long, help = "JSON account data")]
        data: Option<String>,
    },

    /// Get an account by ID
    #[command(after_help = "PARAMETERS:\n  \
        --id                string   [REQUIRED]  Account ID\n\n\
        For full docs: apollo docs accounts.get")]
    Get {
        #[arg(long)]
        id: String,
    },

    /// Update an existing account
    #[command(after_help = "PARAMETERS:\n  \
        --id                string   [REQUIRED]  Account ID\n  \
        name                string   [optional]  Updated name\n  \
        domain              string   [optional]  Updated domain\n\n\
        For full docs: apollo docs accounts.update")]
    Update {
        #[arg(long)]
        id: String,

        #[arg(short, long, help = "JSON update data")]
        data: Option<String>,
    },

    /// Search for accounts
    #[command(after_help = "PARAMETERS:\n  \
        q_keywords          string   [optional]  Search keywords\n  \
        account_stage_ids   array    [optional]  Filter by stage IDs\n  \
        owner_ids           array    [optional]  Filter by owner IDs\n  \
        page                integer  [optional]  Page number\n  \
        per_page            integer  [optional]  Results per page\n\n\
        For full docs: apollo docs accounts.search")]
    Search {
        #[arg(short, long, help = "JSON search criteria")]
        data: Option<String>,
    },

    /// Bulk create accounts
    #[command(after_help = "PARAMETERS:\n  \
        accounts            array    [REQUIRED]  Array of account objects\n\n\
        For full docs: apollo docs accounts.bulk-create")]
    BulkCreate {
        #[arg(short, long, help = "JSON with accounts array")]
        data: Option<String>,
    },

    /// Bulk update accounts
    #[command(after_help = "PARAMETERS:\n  \
        accounts            array    [REQUIRED]  Array of account updates with IDs\n\n\
        For full docs: apollo docs accounts.bulk-update")]
    BulkUpdate {
        #[arg(short, long, help = "JSON with accounts array")]
        data: Option<String>,
    },

    /// Update account owner for multiple accounts
    #[command(after_help = "PARAMETERS:\n  \
        account_ids         array    [REQUIRED]  Account IDs to update\n  \
        owner_id            string   [REQUIRED]  New owner user ID\n\n\
        For full docs: apollo docs accounts.bulk-owner-update")]
    BulkOwnerUpdate {
        #[arg(short, long, help = "JSON with account_ids and owner_id")]
        data: Option<String>,
    },

    /// List all account stages
    #[command(after_help = "No parameters required.\n\n\
        For full docs: apollo docs accounts.stages")]
    Stages,
}

// ============ Deals Commands ============

#[derive(Subcommand, Debug)]
pub enum DealsCommands {
    /// Create a new deal
    #[command(after_help = "PARAMETERS:\n  \
        name                string   [REQUIRED]  Deal name\n  \
        amount              number   [optional]  Deal amount\n  \
        deal_stage_id       string   [optional]  Deal stage ID\n  \
        account_id          string   [optional]  Associated account ID\n  \
        owner_id            string   [optional]  Owner user ID\n  \
        closed_date         string   [optional]  Expected close date (ISO 8601)\n\n\
        For full docs: apollo docs deals.create")]
    Create {
        #[arg(short, long, help = "JSON deal data")]
        data: Option<String>,
    },

    /// List all deals
    #[command(after_help = "No parameters required.\n\n\
        For full docs: apollo docs deals.list")]
    List {
        #[arg(short, long, help = "JSON for pagination")]
        data: Option<String>,
    },

    /// Get a deal by ID
    #[command(after_help = "PARAMETERS:\n  \
        --id                string   [REQUIRED]  Deal ID\n\n\
        For full docs: apollo docs deals.get")]
    Get {
        #[arg(long)]
        id: String,
    },

    /// Update an existing deal
    #[command(after_help = "PARAMETERS:\n  \
        --id                string   [REQUIRED]  Deal ID\n  \
        name                string   [optional]  Updated name\n  \
        amount              number   [optional]  Updated amount\n  \
        deal_stage_id       string   [optional]  New stage ID\n\n\
        For full docs: apollo docs deals.update")]
    Update {
        #[arg(long)]
        id: String,

        #[arg(short, long, help = "JSON update data")]
        data: Option<String>,
    },

    /// List all deal stages
    #[command(after_help = "No parameters required.\n\n\
        For full docs: apollo docs deals.stages")]
    Stages,
}

// ============ Sequences Commands ============

#[derive(Subcommand, Debug)]
pub enum SequencesCommands {
    /// Search for sequences
    #[command(after_help = "PARAMETERS:\n  \
        q_keywords          string   [optional]  Search keywords\n  \
        page                integer  [optional]  Page number\n  \
        per_page            integer  [optional]  Results per page\n\n\
        NOTE: Requires master API key.\n\n\
        For full docs: apollo docs sequences.search")]
    Search {
        #[arg(short, long, help = "JSON search criteria")]
        data: Option<String>,
    },

    /// Activate a sequence
    #[command(after_help = "PARAMETERS:\n  \
        --id                string   [REQUIRED]  Sequence ID\n\n\
        NOTE: Requires master API key.\n\
        Sequence must have at least 1 step configured.\n\n\
        For full docs: apollo docs sequences.activate")]
    Activate {
        /// Sequence ID
        #[arg(long)]
        id: String,
    },

    /// Add contacts to a sequence
    #[command(after_help = "PARAMETERS:\n  \
        --id                string   [REQUIRED]  Sequence ID\n  \
        contact_ids         array    [REQUIRED]  Contact IDs to add\n  \
        send_email_from_email_account_id string [REQUIRED] Email account ID\n\n\
        NOTE: Requires master API key. Only existing contacts can be added.\n\n\
        For full docs: apollo docs sequences.add-contacts")]
    AddContacts {
        /// Sequence ID
        #[arg(long)]
        id: String,

        #[arg(short, long, help = "JSON with contact_ids")]
        data: Option<String>,
    },

    /// Update contact status in a sequence
    #[command(after_help = "PARAMETERS:\n  \
        contact_ids         array    [REQUIRED]  Contact IDs to update\n  \
        emailer_campaign_id string   [REQUIRED]  Sequence ID\n  \
        mode                string   [optional]  'remove' or 'stop' (default: stop)\n\n\
        For full docs: apollo docs sequences.update-status")]
    UpdateStatus {
        #[arg(short, long, help = "JSON with contact_ids, emailer_campaign_id, mode")]
        data: Option<String>,
    },

    /// Search for outreach emails
    #[command(after_help = "No parameters required.\n\n\
        NOTE: Requires master API key\n\n\
        For full docs: apollo docs sequences.emails")]
    Emails {
        #[arg(short, long, help = "JSON for optional filters")]
        data: Option<String>,
    },

    /// Get email statistics
    #[command(after_help = "PARAMETERS:\n  \
        --id                string   [REQUIRED]  Email message ID\n\n\
        For full docs: apollo docs sequences.email-stats")]
    EmailStats {
        #[arg(long)]
        id: String,
    },
}

// ============ Tasks Commands ============

#[derive(Subcommand, Debug)]
pub enum TasksCommands {
    /// Create a new task
    #[command(after_help = "PARAMETERS:\n  \
        type                string   [REQUIRED]  Task type ('call', 'email', 'other')\n  \
        priority            string   [optional]  Priority level\n  \
        due_at              string   [optional]  Due date (ISO 8601)\n  \
        contact_id          string   [optional]  Associated contact ID\n  \
        account_id          string   [optional]  Associated account ID\n  \
        user_id             string   [optional]  Assigned user ID\n  \
        note                string   [optional]  Task description\n\n\
        For full docs: apollo docs tasks.create")]
    Create {
        #[arg(short, long, help = "JSON task data")]
        data: Option<String>,
    },

    /// Bulk create tasks
    #[command(after_help = "PARAMETERS:\n  \
        tasks               array    [REQUIRED]  Array of task objects\n\n\
        For full docs: apollo docs tasks.bulk-create")]
    BulkCreate {
        #[arg(short, long, help = "JSON with tasks array")]
        data: Option<String>,
    },

    /// Search for tasks
    #[command(after_help = "PARAMETERS:\n  \
        user_ids            array    [optional]  Filter by assigned users\n  \
        type                string   [optional]  Filter by task type\n  \
        completed           boolean  [optional]  Filter by completion status\n  \
        page                integer  [optional]  Page number\n  \
        per_page            integer  [optional]  Results per page\n\n\
        For full docs: apollo docs tasks.search")]
    Search {
        #[arg(short, long, help = "JSON search criteria")]
        data: Option<String>,
    },
}

// ============ Calls Commands ============

#[derive(Subcommand, Debug)]
pub enum CallsCommands {
    /// Create a call record
    #[command(after_help = "PARAMETERS:\n  \
        contact_id          string   [REQUIRED]  Contact ID\n  \
        user_id             string   [optional]  User who made the call\n  \
        disposition         string   [optional]  Call disposition\n  \
        duration            integer  [optional]  Duration in seconds\n  \
        note                string   [optional]  Call notes\n  \
        called_at           string   [optional]  Timestamp (ISO 8601)\n\n\
        For full docs: apollo docs calls.create")]
    Create {
        #[arg(short, long, help = "JSON call data")]
        data: Option<String>,
    },

    /// Search for calls
    #[command(after_help = "No parameters required.\n\n\
        For full docs: apollo docs calls.search")]
    Search {
        #[arg(short, long, help = "JSON for optional filters")]
        data: Option<String>,
    },

    /// Update a call record
    #[command(after_help = "PARAMETERS:\n  \
        --id                string   [REQUIRED]  Call record ID\n  \
        disposition         string   [optional]  Updated disposition\n  \
        duration            integer  [optional]  Updated duration\n  \
        note                string   [optional]  Updated notes\n\n\
        For full docs: apollo docs calls.update")]
    Update {
        #[arg(long)]
        id: String,

        #[arg(short, long, help = "JSON update data")]
        data: Option<String>,
    },
}

// ============ Miscellaneous Commands ============

#[derive(Subcommand, Debug)]
pub enum MiscCommands {
    /// Test API key validity and connectivity
    #[command(after_help = "No parameters required.\n\n\
        Returns {\"is_logged_in\": true} on success.\n\
        Use to verify your API key before other operations.\n\n\
        For full docs: apollo docs misc.health")]
    Health,

    /// View API usage stats and rate limits
    #[command(after_help = "No parameters required.\n\n\
        NOTE: Requires master API key.\n\
        Shows usage per endpoint and remaining rate limits.\n\n\
        For full docs: apollo docs misc.usage")]
    Usage,

    /// List all users
    #[command(after_help = "No parameters required.\n\n\
        For full docs: apollo docs misc.users")]
    Users,

    /// List email accounts
    #[command(after_help = "No parameters required.\n\n\
        For full docs: apollo docs misc.email-accounts")]
    EmailAccounts,

    /// List all labels/lists
    #[command(after_help = "No parameters required.\n\n\
        For full docs: apollo docs misc.lists")]
    Lists,

    /// List all custom fields
    #[command(after_help = "No parameters required.\n\n\
        NOTE: Requires master API key\n\n\
        For full docs: apollo docs misc.custom-fields")]
    CustomFields,

    /// Create a custom field
    #[command(after_help = "PARAMETERS:\n  \
        name                string   [REQUIRED]  Field name\n  \
        type                string   [REQUIRED]  Field type\n  \
        modality            string   [REQUIRED]  'contact', 'account', or 'deal'\n\n\
        For full docs: apollo docs misc.create-custom-field")]
    CreateCustomField {
        #[arg(short, long, help = "JSON field definition")]
        data: Option<String>,
    },

    /// List all available fields
    #[command(after_help = "No parameters required.\n\n\
        For full docs: apollo docs misc.fields")]
    Fields,
}
