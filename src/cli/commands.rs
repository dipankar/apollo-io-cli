use clap::{Parser, Subcommand};

/// Apollo.io CLI - Agent-friendly interface for Apollo.io APIs
///
/// All commands output JSON. Set APOLLO_API_KEY environment variable for authentication.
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
    Operations,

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
    People {
        #[arg(short, long)]
        data: Option<String>,
    },

    /// Enrich data for multiple people (up to 10)
    ///
    /// Example: apollo enrichment people-bulk --data '[{"email": "a@example.com"}, {"email": "b@example.com"}]'
    PeopleBulk {
        #[arg(short, long)]
        data: Option<String>,
    },

    /// Enrich data for a single organization
    ///
    /// Example: apollo enrichment organization --domain "example.com"
    Organization {
        /// Domain to look up
        #[arg(long)]
        domain: Option<String>,

        #[arg(short, long)]
        data: Option<String>,
    },

    /// Enrich data for multiple organizations
    OrganizationBulk {
        #[arg(short, long)]
        data: Option<String>,
    },
}

// ============ Search Commands ============

#[derive(Subcommand, Debug)]
pub enum SearchCommands {
    /// Search for people in Apollo database
    ///
    /// Example: apollo search people --data '{"q_keywords": "engineer", "person_titles": ["CTO"]}'
    People {
        #[arg(short, long)]
        data: Option<String>,
    },

    /// Search for organizations
    ///
    /// Example: apollo search organizations --data '{"q_keywords": "technology"}'
    Organizations {
        #[arg(short, long)]
        data: Option<String>,
    },

    /// Get job postings for an organization
    JobPostings {
        /// Organization ID
        #[arg(long)]
        id: String,
    },

    /// Get complete organization info
    OrganizationInfo {
        /// Organization ID
        #[arg(long)]
        id: String,
    },

    /// Search for news articles
    News {
        #[arg(short, long)]
        data: Option<String>,
    },
}

// ============ Contacts Commands ============

#[derive(Subcommand, Debug)]
pub enum ContactsCommands {
    /// Create a new contact
    ///
    /// Example: apollo contacts create --data '{"first_name": "John", "last_name": "Doe", "email": "john@example.com"}'
    Create {
        #[arg(short, long)]
        data: Option<String>,
    },

    /// Get a contact by ID
    Get {
        #[arg(long)]
        id: String,
    },

    /// Update an existing contact
    Update {
        #[arg(long)]
        id: String,

        #[arg(short, long)]
        data: Option<String>,
    },

    /// Search for contacts
    Search {
        #[arg(short, long)]
        data: Option<String>,
    },

    /// Bulk create contacts
    BulkCreate {
        #[arg(short, long)]
        data: Option<String>,
    },

    /// Bulk update contacts
    BulkUpdate {
        #[arg(short, long)]
        data: Option<String>,
    },

    /// Update contact stage for multiple contacts
    BulkStageUpdate {
        #[arg(short, long)]
        data: Option<String>,
    },

    /// Update contact owner for multiple contacts
    BulkOwnerUpdate {
        #[arg(short, long)]
        data: Option<String>,
    },

    /// List all contact stages
    Stages,
}

// ============ Accounts Commands ============

#[derive(Subcommand, Debug)]
pub enum AccountsCommands {
    /// Create a new account
    Create {
        #[arg(short, long)]
        data: Option<String>,
    },

    /// Get an account by ID
    Get {
        #[arg(long)]
        id: String,
    },

    /// Update an existing account
    Update {
        #[arg(long)]
        id: String,

        #[arg(short, long)]
        data: Option<String>,
    },

    /// Search for accounts
    Search {
        #[arg(short, long)]
        data: Option<String>,
    },

    /// Bulk create accounts
    BulkCreate {
        #[arg(short, long)]
        data: Option<String>,
    },

    /// Bulk update accounts
    BulkUpdate {
        #[arg(short, long)]
        data: Option<String>,
    },

    /// Update account owner for multiple accounts
    BulkOwnerUpdate {
        #[arg(short, long)]
        data: Option<String>,
    },

    /// List all account stages
    Stages,
}

// ============ Deals Commands ============

#[derive(Subcommand, Debug)]
pub enum DealsCommands {
    /// Create a new deal
    Create {
        #[arg(short, long)]
        data: Option<String>,
    },

    /// List all deals
    List {
        #[arg(short, long)]
        data: Option<String>,
    },

    /// Get a deal by ID
    Get {
        #[arg(long)]
        id: String,
    },

    /// Update an existing deal
    Update {
        #[arg(long)]
        id: String,

        #[arg(short, long)]
        data: Option<String>,
    },

    /// List all deal stages
    Stages,
}

// ============ Sequences Commands ============

#[derive(Subcommand, Debug)]
pub enum SequencesCommands {
    /// Search for sequences
    Search {
        #[arg(short, long)]
        data: Option<String>,
    },

    /// Add contacts to a sequence
    AddContacts {
        #[arg(short, long)]
        data: Option<String>,
    },

    /// Update contact status in a sequence
    UpdateStatus {
        #[arg(short, long)]
        data: Option<String>,
    },

    /// Search for outreach emails
    Emails {
        #[arg(short, long)]
        data: Option<String>,
    },

    /// Get email statistics
    EmailStats {
        #[arg(long)]
        id: String,
    },
}

// ============ Tasks Commands ============

#[derive(Subcommand, Debug)]
pub enum TasksCommands {
    /// Create a new task
    Create {
        #[arg(short, long)]
        data: Option<String>,
    },

    /// Bulk create tasks
    BulkCreate {
        #[arg(short, long)]
        data: Option<String>,
    },

    /// Search for tasks
    Search {
        #[arg(short, long)]
        data: Option<String>,
    },
}

// ============ Calls Commands ============

#[derive(Subcommand, Debug)]
pub enum CallsCommands {
    /// Create a call record
    Create {
        #[arg(short, long)]
        data: Option<String>,
    },

    /// Search for calls
    Search {
        #[arg(short, long)]
        data: Option<String>,
    },

    /// Update a call record
    Update {
        #[arg(long)]
        id: String,

        #[arg(short, long)]
        data: Option<String>,
    },
}

// ============ Miscellaneous Commands ============

#[derive(Subcommand, Debug)]
pub enum MiscCommands {
    /// View API usage stats and rate limits
    Usage,

    /// List all users
    Users,

    /// List email accounts
    EmailAccounts,

    /// List all labels/lists
    Lists,

    /// List all custom fields
    CustomFields,

    /// Create a custom field
    CreateCustomField {
        #[arg(short, long)]
        data: Option<String>,
    },

    /// List all available fields
    Fields,
}
