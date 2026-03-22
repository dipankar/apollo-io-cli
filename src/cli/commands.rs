use clap::{Parser, Subcommand};

/// Apollo.io CLI - Agent-friendly interface for Apollo.io APIs
///
/// All commands output JSON. Set APOLLO_API_KEY environment variable for authentication.
///
/// For detailed documentation on any operation, use:
///   apollo docs <operation>     # Full parameter documentation
///   apollo schema <operation>   # JSON Schema for input validation
///   apollo operations           # List all available operations
#[derive(Parser, Debug)]
#[command(name = "apollo")]
#[command(version, about, long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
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

    /// Enrichment endpoints - Enrich people and organization data
    #[command(subcommand)]
    Enrichment(EnrichmentCommands),

    /// Search endpoints - Search for people, organizations, and more
    #[command(subcommand)]
    Search(SearchCommands),

    /// Contact management endpoints
    #[command(subcommand)]
    Contacts(ContactsCommands),

    /// Account management endpoints
    #[command(subcommand)]
    Accounts(AccountsCommands),

    /// Deal management endpoints
    #[command(subcommand)]
    Deals(DealsCommands),

    /// Sequence management endpoints
    #[command(subcommand)]
    Sequences(SequencesCommands),

    /// Task management endpoints
    #[command(subcommand)]
    Tasks(TasksCommands),

    /// Call record endpoints
    #[command(subcommand)]
    Calls(CallsCommands),

    /// Miscellaneous endpoints (users, email accounts, etc.)
    #[command(subcommand)]
    Misc(MiscCommands),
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
    /// Search for people in Apollo database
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
        For full docs: apollo docs search.people")]
    People {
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
        For full docs: apollo docs sequences.search")]
    Search {
        #[arg(short, long, help = "JSON search criteria")]
        data: Option<String>,
    },

    /// Add contacts to a sequence
    #[command(after_help = "PARAMETERS:\n  \
        contact_ids         array    [REQUIRED]  Contact IDs to add\n  \
        emailer_campaign_id string   [REQUIRED]  Sequence ID\n  \
        send_email_from_email_account_id string [REQUIRED] Email account ID\n\n\
        NOTE: Requires master API key\n\n\
        For full docs: apollo docs sequences.add-contacts")]
    AddContacts {
        #[arg(short, long, help = "JSON with contact_ids and sequence info")]
        data: Option<String>,
    },

    /// Update contact status in a sequence
    #[command(after_help = "PARAMETERS:\n  \
        contact_id          string   [REQUIRED]  Contact ID\n  \
        emailer_campaign_id string   [REQUIRED]  Sequence ID\n  \
        status              string   [REQUIRED]  New status (e.g., 'paused')\n\n\
        For full docs: apollo docs sequences.update-status")]
    UpdateStatus {
        #[arg(short, long, help = "JSON with contact_id, emailer_campaign_id, status")]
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
    /// View API usage stats and rate limits
    #[command(after_help = "No parameters required.\n\n\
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
