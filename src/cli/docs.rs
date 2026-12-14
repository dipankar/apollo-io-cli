//! Documentation registry for all Apollo.io API operations.
//!
//! This module provides comprehensive documentation for all 52 API operations,
//! including parameters, examples, and response hints.

use serde::Serialize;

/// Documentation for a single operation parameter.
#[derive(Debug, Clone, Serialize)]
pub struct ParamDoc {
    pub name: &'static str,
    pub param_type: &'static str,
    pub required: bool,
    pub description: &'static str,
}

/// Complete documentation for an API operation.
#[derive(Debug, Clone, Serialize)]
pub struct OperationDoc {
    pub operation: &'static str,
    pub category: &'static str,
    pub description: &'static str,
    pub endpoint: &'static str,
    pub method: &'static str,
    pub requires_id: bool,
    pub parameters: &'static [ParamDoc],
    pub example_data: &'static str,
    pub notes: Option<&'static str>,
}

// ============================================================================
// ENRICHMENT OPERATIONS
// ============================================================================

pub const ENRICHMENT_PEOPLE: OperationDoc = OperationDoc {
    operation: "enrichment.people",
    category: "enrichment",
    description: "Enrich data for a single person using email, name, or LinkedIn URL",
    endpoint: "POST /people/match",
    method: "POST",
    requires_id: false,
    parameters: &[
        ParamDoc {
            name: "email",
            param_type: "string",
            required: false,
            description: "Person's email address",
        },
        ParamDoc {
            name: "first_name",
            param_type: "string",
            required: false,
            description: "Person's first name",
        },
        ParamDoc {
            name: "last_name",
            param_type: "string",
            required: false,
            description: "Person's last name",
        },
        ParamDoc {
            name: "organization_name",
            param_type: "string",
            required: false,
            description: "Company name",
        },
        ParamDoc {
            name: "domain",
            param_type: "string",
            required: false,
            description: "Company domain",
        },
        ParamDoc {
            name: "linkedin_url",
            param_type: "string",
            required: false,
            description: "LinkedIn profile URL",
        },
        ParamDoc {
            name: "reveal_personal_emails",
            param_type: "boolean",
            required: false,
            description: "Include personal emails in results",
        },
        ParamDoc {
            name: "reveal_phone_number",
            param_type: "boolean",
            required: false,
            description: "Include phone numbers in results",
        },
    ],
    example_data: r#"{"email": "john@example.com", "reveal_personal_emails": true}"#,
    notes: Some("At least one identifier is required: email, name+company, or LinkedIn URL"),
};

pub const ENRICHMENT_PEOPLE_BULK: OperationDoc = OperationDoc {
    operation: "enrichment.people-bulk",
    category: "enrichment",
    description: "Enrich data for multiple people (up to 10 per request)",
    endpoint: "POST /people/bulk_match",
    method: "POST",
    requires_id: false,
    parameters: &[
        ParamDoc {
            name: "details",
            param_type: "array",
            required: true,
            description: "Array of person objects (max 10)",
        },
        ParamDoc {
            name: "reveal_personal_emails",
            param_type: "boolean",
            required: false,
            description: "Include personal emails",
        },
        ParamDoc {
            name: "reveal_phone_number",
            param_type: "boolean",
            required: false,
            description: "Include phone numbers",
        },
    ],
    example_data: r#"{"details": [{"email": "john@example.com"}, {"email": "jane@example.com"}]}"#,
    notes: Some("Maximum 10 people per request"),
};

pub const ENRICHMENT_ORGANIZATION: OperationDoc = OperationDoc {
    operation: "enrichment.organization",
    category: "enrichment",
    description: "Enrich data for a single organization by domain",
    endpoint: "GET /organizations/enrich",
    method: "GET",
    requires_id: false,
    parameters: &[ParamDoc {
        name: "domain",
        param_type: "string",
        required: true,
        description: "Company domain (e.g., example.com)",
    }],
    example_data: r#"{"domain": "openai.com"}"#,
    notes: None,
};

pub const ENRICHMENT_ORGANIZATION_BULK: OperationDoc = OperationDoc {
    operation: "enrichment.organization-bulk",
    category: "enrichment",
    description: "Enrich data for multiple organizations",
    endpoint: "POST /organizations/bulk_enrich",
    method: "POST",
    requires_id: false,
    parameters: &[ParamDoc {
        name: "domains",
        param_type: "array",
        required: true,
        description: "Array of domain strings",
    }],
    example_data: r#"{"domains": ["openai.com", "anthropic.com", "google.com"]}"#,
    notes: None,
};

// ============================================================================
// SEARCH OPERATIONS
// ============================================================================

pub const SEARCH_PEOPLE: OperationDoc = OperationDoc {
    operation: "search.people",
    category: "search",
    description: "Search for people in Apollo's database",
    endpoint: "POST /mixed_people/search",
    method: "POST",
    requires_id: false,
    parameters: &[
        ParamDoc {
            name: "q_keywords",
            param_type: "string",
            required: false,
            description: "Search keywords",
        },
        ParamDoc {
            name: "person_titles",
            param_type: "array",
            required: false,
            description: "Job titles to filter (e.g., [\"CTO\", \"VP Engineering\"])",
        },
        ParamDoc {
            name: "person_locations",
            param_type: "array",
            required: false,
            description: "Locations (e.g., [\"San Francisco, CA\"])",
        },
        ParamDoc {
            name: "person_seniorities",
            param_type: "array",
            required: false,
            description: "Seniority levels",
        },
        ParamDoc {
            name: "organization_domains",
            param_type: "array",
            required: false,
            description: "Company domains to filter",
        },
        ParamDoc {
            name: "organization_locations",
            param_type: "array",
            required: false,
            description: "Company locations",
        },
        ParamDoc {
            name: "page",
            param_type: "integer",
            required: false,
            description: "Page number (default: 1)",
        },
        ParamDoc {
            name: "per_page",
            param_type: "integer",
            required: false,
            description: "Results per page (default: 25)",
        },
    ],
    example_data: r#"{"q_keywords": "software engineer", "person_titles": ["CTO"], "per_page": 10}"#,
    notes: Some(
        "CREDITS: Consumes API credits. TIP: Use search.people-api for credit-free prospecting.",
    ),
};

pub const SEARCH_PEOPLE_API: OperationDoc = OperationDoc {
    operation: "search.people-api",
    category: "search",
    description: "Search for people (API-optimized, credit-free)",
    endpoint: "POST /mixed_people/api_search",
    method: "POST",
    requires_id: false,
    parameters: &[
        ParamDoc { name: "q_keywords", param_type: "string", required: false, description: "Search keywords" },
        ParamDoc { name: "person_titles", param_type: "array", required: false, description: "Job titles to filter" },
        ParamDoc { name: "person_locations", param_type: "array", required: false, description: "Locations" },
        ParamDoc { name: "person_seniorities", param_type: "array", required: false, description: "Seniority levels" },
        ParamDoc { name: "organization_domains", param_type: "array", required: false, description: "Company domains" },
        ParamDoc { name: "page", param_type: "integer", required: false, description: "Page number (default: 1)" },
        ParamDoc { name: "per_page", param_type: "integer", required: false, description: "Results per page (max: 100)" },
    ],
    example_data: r#"{"q_keywords": "software engineer", "person_titles": ["CTO"], "per_page": 10}"#,
    notes: Some("CREDIT-FREE: Does not consume credits. Requires master API key. Does NOT return email/phone - use enrichment after. Limit: 50,000 records (100/page, 500 pages)."),
};

pub const SEARCH_ORGANIZATIONS: OperationDoc = OperationDoc {
    operation: "search.organizations",
    category: "search",
    description: "Search for organizations in Apollo's database",
    endpoint: "POST /mixed_companies/search",
    method: "POST",
    requires_id: false,
    parameters: &[
        ParamDoc {
            name: "q_keywords",
            param_type: "string",
            required: false,
            description: "Search keywords",
        },
        ParamDoc {
            name: "organization_locations",
            param_type: "array",
            required: false,
            description: "Company locations",
        },
        ParamDoc {
            name: "organization_num_employees_ranges",
            param_type: "array",
            required: false,
            description: "Employee count ranges",
        },
        ParamDoc {
            name: "organization_industry_tag_ids",
            param_type: "array",
            required: false,
            description: "Industry filter IDs",
        },
        ParamDoc {
            name: "page",
            param_type: "integer",
            required: false,
            description: "Page number",
        },
        ParamDoc {
            name: "per_page",
            param_type: "integer",
            required: false,
            description: "Results per page",
        },
    ],
    example_data: r#"{"q_keywords": "artificial intelligence", "per_page": 10}"#,
    notes: None,
};

pub const SEARCH_JOB_POSTINGS: OperationDoc = OperationDoc {
    operation: "search.job-postings",
    category: "search",
    description: "Get job postings for a specific organization",
    endpoint: "GET /organizations/{id}/job_postings",
    method: "GET",
    requires_id: true,
    parameters: &[],
    example_data: r#"{}"#,
    notes: Some("Requires --id flag with organization ID"),
};

pub const SEARCH_ORGANIZATION_INFO: OperationDoc = OperationDoc {
    operation: "search.organization-info",
    category: "search",
    description: "Get complete information about an organization",
    endpoint: "GET /organizations/{id}",
    method: "GET",
    requires_id: true,
    parameters: &[],
    example_data: r#"{}"#,
    notes: Some("Requires --id flag with organization ID"),
};

pub const SEARCH_NEWS: OperationDoc = OperationDoc {
    operation: "search.news",
    category: "search",
    description: "Search for news articles",
    endpoint: "POST /news_articles/search",
    method: "POST",
    requires_id: false,
    parameters: &[
        ParamDoc {
            name: "q_keywords",
            param_type: "string",
            required: false,
            description: "Search keywords",
        },
        ParamDoc {
            name: "organization_ids",
            param_type: "array",
            required: false,
            description: "Filter by organization IDs",
        },
        ParamDoc {
            name: "page",
            param_type: "integer",
            required: false,
            description: "Page number",
        },
        ParamDoc {
            name: "per_page",
            param_type: "integer",
            required: false,
            description: "Results per page",
        },
    ],
    example_data: r#"{"q_keywords": "funding", "per_page": 10}"#,
    notes: None,
};

// ============================================================================
// CONTACTS OPERATIONS
// ============================================================================

pub const CONTACTS_CREATE: OperationDoc = OperationDoc {
    operation: "contacts.create",
    category: "contacts",
    description: "Create a new contact in your Apollo database",
    endpoint: "POST /contacts",
    method: "POST",
    requires_id: false,
    parameters: &[
        ParamDoc {
            name: "first_name",
            param_type: "string",
            required: true,
            description: "Contact's first name",
        },
        ParamDoc {
            name: "last_name",
            param_type: "string",
            required: false,
            description: "Contact's last name",
        },
        ParamDoc {
            name: "email",
            param_type: "string",
            required: false,
            description: "Email address",
        },
        ParamDoc {
            name: "title",
            param_type: "string",
            required: false,
            description: "Job title",
        },
        ParamDoc {
            name: "organization_name",
            param_type: "string",
            required: false,
            description: "Company name",
        },
        ParamDoc {
            name: "account_id",
            param_type: "string",
            required: false,
            description: "Associated account ID",
        },
        ParamDoc {
            name: "owner_id",
            param_type: "string",
            required: false,
            description: "Owner user ID",
        },
        ParamDoc {
            name: "label_names",
            param_type: "array",
            required: false,
            description: "Labels to apply",
        },
    ],
    example_data: r#"{"first_name": "John", "last_name": "Doe", "email": "john@example.com"}"#,
    notes: None,
};

pub const CONTACTS_GET: OperationDoc = OperationDoc {
    operation: "contacts.get",
    category: "contacts",
    description: "Get a contact by ID",
    endpoint: "GET /contacts/{id}",
    method: "GET",
    requires_id: true,
    parameters: &[],
    example_data: r#"{}"#,
    notes: Some("Requires --id flag with contact ID"),
};

pub const CONTACTS_UPDATE: OperationDoc = OperationDoc {
    operation: "contacts.update",
    category: "contacts",
    description: "Update an existing contact",
    endpoint: "PATCH /contacts/{id}",
    method: "PATCH",
    requires_id: true,
    parameters: &[
        ParamDoc {
            name: "first_name",
            param_type: "string",
            required: false,
            description: "Updated first name",
        },
        ParamDoc {
            name: "last_name",
            param_type: "string",
            required: false,
            description: "Updated last name",
        },
        ParamDoc {
            name: "email",
            param_type: "string",
            required: false,
            description: "Updated email",
        },
        ParamDoc {
            name: "title",
            param_type: "string",
            required: false,
            description: "Updated title",
        },
    ],
    example_data: r#"{"title": "Senior Software Engineer"}"#,
    notes: Some("Requires --id flag with contact ID"),
};

pub const CONTACTS_SEARCH: OperationDoc = OperationDoc {
    operation: "contacts.search",
    category: "contacts",
    description: "Search for contacts in your database",
    endpoint: "POST /contacts/search",
    method: "POST",
    requires_id: false,
    parameters: &[
        ParamDoc {
            name: "q_keywords",
            param_type: "string",
            required: false,
            description: "Search keywords",
        },
        ParamDoc {
            name: "contact_stage_ids",
            param_type: "array",
            required: false,
            description: "Filter by stage IDs",
        },
        ParamDoc {
            name: "owner_ids",
            param_type: "array",
            required: false,
            description: "Filter by owner IDs",
        },
        ParamDoc {
            name: "page",
            param_type: "integer",
            required: false,
            description: "Page number",
        },
        ParamDoc {
            name: "per_page",
            param_type: "integer",
            required: false,
            description: "Results per page",
        },
    ],
    example_data: r#"{"q_keywords": "john", "per_page": 25}"#,
    notes: None,
};

pub const CONTACTS_BULK_CREATE: OperationDoc = OperationDoc {
    operation: "contacts.bulk-create",
    category: "contacts",
    description: "Bulk create multiple contacts",
    endpoint: "POST /contacts/bulk_create",
    method: "POST",
    requires_id: false,
    parameters: &[ParamDoc {
        name: "contacts",
        param_type: "array",
        required: true,
        description: "Array of contact objects",
    }],
    example_data: r#"{"contacts": [{"first_name": "John", "email": "john@example.com"}]}"#,
    notes: None,
};

pub const CONTACTS_BULK_UPDATE: OperationDoc = OperationDoc {
    operation: "contacts.bulk-update",
    category: "contacts",
    description: "Bulk update multiple contacts",
    endpoint: "POST /contacts/bulk_update",
    method: "POST",
    requires_id: false,
    parameters: &[ParamDoc {
        name: "contacts",
        param_type: "array",
        required: true,
        description: "Array of contact updates with IDs",
    }],
    example_data: r#"{"contacts": [{"id": "con_abc", "title": "Manager"}]}"#,
    notes: None,
};

pub const CONTACTS_BULK_STAGE_UPDATE: OperationDoc = OperationDoc {
    operation: "contacts.bulk-stage-update",
    category: "contacts",
    description: "Update the stage for multiple contacts",
    endpoint: "POST /contacts/bulk_stage_update",
    method: "POST",
    requires_id: false,
    parameters: &[
        ParamDoc {
            name: "contact_ids",
            param_type: "array",
            required: true,
            description: "Contact IDs to update",
        },
        ParamDoc {
            name: "contact_stage_id",
            param_type: "string",
            required: true,
            description: "New stage ID",
        },
    ],
    example_data: r#"{"contact_ids": ["con_abc", "con_def"], "contact_stage_id": "stage_qualified"}"#,
    notes: None,
};

pub const CONTACTS_BULK_OWNER_UPDATE: OperationDoc = OperationDoc {
    operation: "contacts.bulk-owner-update",
    category: "contacts",
    description: "Update the owner for multiple contacts",
    endpoint: "POST /contacts/bulk_owner_update",
    method: "POST",
    requires_id: false,
    parameters: &[
        ParamDoc {
            name: "contact_ids",
            param_type: "array",
            required: true,
            description: "Contact IDs to update",
        },
        ParamDoc {
            name: "owner_id",
            param_type: "string",
            required: true,
            description: "New owner user ID",
        },
    ],
    example_data: r#"{"contact_ids": ["con_abc", "con_def"], "owner_id": "user_xyz"}"#,
    notes: None,
};

pub const CONTACTS_STAGES: OperationDoc = OperationDoc {
    operation: "contacts.stages",
    category: "contacts",
    description: "List all contact stages",
    endpoint: "GET /contact_stages",
    method: "GET",
    requires_id: false,
    parameters: &[],
    example_data: r#"{}"#,
    notes: None,
};

// ============================================================================
// ACCOUNTS OPERATIONS
// ============================================================================

pub const ACCOUNTS_CREATE: OperationDoc = OperationDoc {
    operation: "accounts.create",
    category: "accounts",
    description: "Create a new account",
    endpoint: "POST /accounts",
    method: "POST",
    requires_id: false,
    parameters: &[
        ParamDoc {
            name: "name",
            param_type: "string",
            required: true,
            description: "Account name",
        },
        ParamDoc {
            name: "domain",
            param_type: "string",
            required: false,
            description: "Company domain",
        },
        ParamDoc {
            name: "owner_id",
            param_type: "string",
            required: false,
            description: "Owner user ID",
        },
    ],
    example_data: r#"{"name": "Acme Corporation", "domain": "acme.com"}"#,
    notes: None,
};

pub const ACCOUNTS_GET: OperationDoc = OperationDoc {
    operation: "accounts.get",
    category: "accounts",
    description: "Get an account by ID",
    endpoint: "GET /accounts/{id}",
    method: "GET",
    requires_id: true,
    parameters: &[],
    example_data: r#"{}"#,
    notes: Some("Requires --id flag with account ID"),
};

pub const ACCOUNTS_UPDATE: OperationDoc = OperationDoc {
    operation: "accounts.update",
    category: "accounts",
    description: "Update an existing account",
    endpoint: "PATCH /accounts/{id}",
    method: "PATCH",
    requires_id: true,
    parameters: &[
        ParamDoc {
            name: "name",
            param_type: "string",
            required: false,
            description: "Updated name",
        },
        ParamDoc {
            name: "domain",
            param_type: "string",
            required: false,
            description: "Updated domain",
        },
    ],
    example_data: r#"{"name": "Acme Corp International"}"#,
    notes: Some("Requires --id flag with account ID"),
};

pub const ACCOUNTS_SEARCH: OperationDoc = OperationDoc {
    operation: "accounts.search",
    category: "accounts",
    description: "Search for accounts in your database",
    endpoint: "POST /accounts/search",
    method: "POST",
    requires_id: false,
    parameters: &[
        ParamDoc {
            name: "q_keywords",
            param_type: "string",
            required: false,
            description: "Search keywords",
        },
        ParamDoc {
            name: "account_stage_ids",
            param_type: "array",
            required: false,
            description: "Filter by stage IDs",
        },
        ParamDoc {
            name: "owner_ids",
            param_type: "array",
            required: false,
            description: "Filter by owner IDs",
        },
        ParamDoc {
            name: "page",
            param_type: "integer",
            required: false,
            description: "Page number",
        },
        ParamDoc {
            name: "per_page",
            param_type: "integer",
            required: false,
            description: "Results per page",
        },
    ],
    example_data: r#"{"q_keywords": "technology", "per_page": 25}"#,
    notes: None,
};

pub const ACCOUNTS_BULK_CREATE: OperationDoc = OperationDoc {
    operation: "accounts.bulk-create",
    category: "accounts",
    description: "Bulk create multiple accounts",
    endpoint: "POST /accounts/bulk_create",
    method: "POST",
    requires_id: false,
    parameters: &[ParamDoc {
        name: "accounts",
        param_type: "array",
        required: true,
        description: "Array of account objects",
    }],
    example_data: r#"{"accounts": [{"name": "Company A", "domain": "companya.com"}]}"#,
    notes: None,
};

pub const ACCOUNTS_BULK_UPDATE: OperationDoc = OperationDoc {
    operation: "accounts.bulk-update",
    category: "accounts",
    description: "Bulk update multiple accounts",
    endpoint: "POST /accounts/bulk_update",
    method: "POST",
    requires_id: false,
    parameters: &[ParamDoc {
        name: "accounts",
        param_type: "array",
        required: true,
        description: "Array of account updates with IDs",
    }],
    example_data: r#"{"accounts": [{"id": "acc_abc", "name": "Updated Company A"}]}"#,
    notes: None,
};

pub const ACCOUNTS_BULK_OWNER_UPDATE: OperationDoc = OperationDoc {
    operation: "accounts.bulk-owner-update",
    category: "accounts",
    description: "Update the owner for multiple accounts",
    endpoint: "POST /accounts/bulk_owner_update",
    method: "POST",
    requires_id: false,
    parameters: &[
        ParamDoc {
            name: "account_ids",
            param_type: "array",
            required: true,
            description: "Account IDs to update",
        },
        ParamDoc {
            name: "owner_id",
            param_type: "string",
            required: true,
            description: "New owner user ID",
        },
    ],
    example_data: r#"{"account_ids": ["acc_abc", "acc_def"], "owner_id": "user_xyz"}"#,
    notes: None,
};

pub const ACCOUNTS_STAGES: OperationDoc = OperationDoc {
    operation: "accounts.stages",
    category: "accounts",
    description: "List all account stages",
    endpoint: "GET /account_stages",
    method: "GET",
    requires_id: false,
    parameters: &[],
    example_data: r#"{}"#,
    notes: None,
};

// ============================================================================
// DEALS OPERATIONS
// ============================================================================

pub const DEALS_CREATE: OperationDoc = OperationDoc {
    operation: "deals.create",
    category: "deals",
    description: "Create a new deal (opportunity)",
    endpoint: "POST /opportunities",
    method: "POST",
    requires_id: false,
    parameters: &[
        ParamDoc {
            name: "name",
            param_type: "string",
            required: true,
            description: "Deal name",
        },
        ParamDoc {
            name: "amount",
            param_type: "number",
            required: false,
            description: "Deal amount",
        },
        ParamDoc {
            name: "opportunity_stage_id",
            param_type: "string",
            required: false,
            description: "Deal stage ID (use deals.stages to list)",
        },
        ParamDoc {
            name: "account_id",
            param_type: "string",
            required: false,
            description: "Associated account ID",
        },
        ParamDoc {
            name: "owner_id",
            param_type: "string",
            required: false,
            description: "Owner user ID",
        },
        ParamDoc {
            name: "closed_date",
            param_type: "string",
            required: false,
            description: "Expected close date (ISO 8601)",
        },
    ],
    example_data: r#"{"name": "Enterprise License", "amount": 50000, "account_id": "acc_abc123"}"#,
    notes: Some("Requires master API key. Apollo uses 'opportunities' internally for deals."),
};

pub const DEALS_LIST: OperationDoc = OperationDoc {
    operation: "deals.list",
    category: "deals",
    description: "List/search all deals (opportunities)",
    endpoint: "POST /opportunities/search",
    method: "POST",
    requires_id: false,
    parameters: &[
        ParamDoc {
            name: "page",
            param_type: "integer",
            required: false,
            description: "Page number (default: 1)",
        },
        ParamDoc {
            name: "per_page",
            param_type: "integer",
            required: false,
            description: "Results per page (default: 25)",
        },
    ],
    example_data: r#"{"page": 1, "per_page": 25}"#,
    notes: Some("Requires master API key. Limit: 50,000 records (100/page, 500 pages max)."),
};

pub const DEALS_GET: OperationDoc = OperationDoc {
    operation: "deals.get",
    category: "deals",
    description: "Get a deal by ID",
    endpoint: "GET /opportunities/{id}",
    method: "GET",
    requires_id: true,
    parameters: &[],
    example_data: r#"{}"#,
    notes: Some("Requires --id flag with deal/opportunity ID. Requires master API key."),
};

pub const DEALS_UPDATE: OperationDoc = OperationDoc {
    operation: "deals.update",
    category: "deals",
    description: "Update an existing deal",
    endpoint: "PATCH /opportunities/{id}",
    method: "PATCH",
    requires_id: true,
    parameters: &[
        ParamDoc {
            name: "name",
            param_type: "string",
            required: false,
            description: "Updated name",
        },
        ParamDoc {
            name: "amount",
            param_type: "number",
            required: false,
            description: "Updated amount",
        },
        ParamDoc {
            name: "opportunity_stage_id",
            param_type: "string",
            required: false,
            description: "New stage ID",
        },
    ],
    example_data: r#"{"amount": 75000, "opportunity_stage_id": "stage_closed_won"}"#,
    notes: Some("Requires --id flag with deal ID. Requires master API key."),
};

pub const DEALS_STAGES: OperationDoc = OperationDoc {
    operation: "deals.stages",
    category: "deals",
    description: "List all deal stages",
    endpoint: "GET /opportunity_stages",
    method: "GET",
    requires_id: false,
    parameters: &[],
    example_data: r#"{}"#,
    notes: Some("Requires master API key. Use stage IDs when creating/updating deals."),
};

// ============================================================================
// SEQUENCES OPERATIONS
// ============================================================================

pub const SEQUENCES_SEARCH: OperationDoc = OperationDoc {
    operation: "sequences.search",
    category: "sequences",
    description: "Search for sequences/email campaigns",
    endpoint: "POST /emailer_campaigns/search",
    method: "POST",
    requires_id: false,
    parameters: &[
        ParamDoc {
            name: "q_keywords",
            param_type: "string",
            required: false,
            description: "Search keywords",
        },
        ParamDoc {
            name: "page",
            param_type: "integer",
            required: false,
            description: "Page number",
        },
        ParamDoc {
            name: "per_page",
            param_type: "integer",
            required: false,
            description: "Results per page",
        },
    ],
    example_data: r#"{"q_keywords": "onboarding", "per_page": 10}"#,
    notes: Some("Requires master API key."),
};

pub const SEQUENCES_ACTIVATE: OperationDoc = OperationDoc {
    operation: "sequences.activate",
    category: "sequences",
    description: "Activate a sequence",
    endpoint: "POST /emailer_campaigns/{id}/approve",
    method: "POST",
    requires_id: true,
    parameters: &[],
    example_data: r#"{}"#,
    notes: Some("Requires --id flag with sequence ID. Requires master API key. Sequence must have at least 1 step configured."),
};

pub const SEQUENCES_ADD_CONTACTS: OperationDoc = OperationDoc {
    operation: "sequences.add-contacts",
    category: "sequences",
    description: "Add contacts to a sequence",
    endpoint: "POST /emailer_campaigns/{id}/add_contact_ids",
    method: "POST",
    requires_id: true,
    parameters: &[
        ParamDoc { name: "contact_ids", param_type: "array", required: true, description: "Contact IDs to add" },
        ParamDoc { name: "emailer_campaign_id", param_type: "string", required: false, description: "Sequence ID (can also use --id flag)" },
        ParamDoc { name: "send_email_from_email_account_id", param_type: "string", required: true, description: "Email account ID to send from" },
    ],
    example_data: r#"{"contact_ids": ["con_abc"], "send_email_from_email_account_id": "email_123"}"#,
    notes: Some("Requires --id flag with sequence ID. Requires master API key. Only existing contacts can be added."),
};

pub const SEQUENCES_UPDATE_STATUS: OperationDoc = OperationDoc {
    operation: "sequences.update-status",
    category: "sequences",
    description: "Remove or stop contacts in a sequence",
    endpoint: "POST /emailer_campaigns/remove_or_stop_contact_ids",
    method: "POST",
    requires_id: false,
    parameters: &[
        ParamDoc {
            name: "contact_ids",
            param_type: "array",
            required: true,
            description: "Contact IDs to remove/stop",
        },
        ParamDoc {
            name: "emailer_campaign_id",
            param_type: "string",
            required: true,
            description: "Sequence ID",
        },
        ParamDoc {
            name: "mode",
            param_type: "string",
            required: false,
            description: "Mode: 'remove' or 'stop' (default: stop)",
        },
    ],
    example_data: r#"{"contact_ids": ["con_abc"], "emailer_campaign_id": "seq_xyz", "mode": "stop"}"#,
    notes: Some(
        "Requires master API key. Use to mark contacts as finished or remove from sequence.",
    ),
};

pub const SEQUENCES_EMAILS: OperationDoc = OperationDoc {
    operation: "sequences.emails",
    category: "sequences",
    description: "Search for outreach emails",
    endpoint: "GET /emailer_messages/search",
    method: "GET",
    requires_id: false,
    parameters: &[],
    example_data: r#"{}"#,
    notes: Some("Requires master API key"),
};

pub const SEQUENCES_EMAIL_STATS: OperationDoc = OperationDoc {
    operation: "sequences.email-stats",
    category: "sequences",
    description: "Get detailed statistics and activities for a specific email",
    endpoint: "GET /emailer_messages/{id}/activities",
    method: "GET",
    requires_id: true,
    parameters: &[],
    example_data: r#"{}"#,
    notes: Some("Requires --id flag with email message ID. Requires master API key. Returns opens, clicks, and contact details."),
};

// ============================================================================
// TASKS OPERATIONS
// ============================================================================

pub const TASKS_CREATE: OperationDoc = OperationDoc {
    operation: "tasks.create",
    category: "tasks",
    description: "Create a new task (convenience wrapper for bulk_create)",
    endpoint: "POST /tasks/bulk_create",
    method: "POST",
    requires_id: false,
    parameters: &[
        ParamDoc {
            name: "type",
            param_type: "string",
            required: true,
            description: "Task type (e.g., 'call', 'email', 'other')",
        },
        ParamDoc {
            name: "priority",
            param_type: "string",
            required: false,
            description: "Priority level",
        },
        ParamDoc {
            name: "due_at",
            param_type: "string",
            required: false,
            description: "Due date (ISO 8601)",
        },
        ParamDoc {
            name: "contact_id",
            param_type: "string",
            required: false,
            description: "Associated contact ID",
        },
        ParamDoc {
            name: "account_id",
            param_type: "string",
            required: false,
            description: "Associated account ID",
        },
        ParamDoc {
            name: "user_id",
            param_type: "string",
            required: false,
            description: "Assigned user ID",
        },
        ParamDoc {
            name: "note",
            param_type: "string",
            required: false,
            description: "Task description",
        },
    ],
    example_data: r#"{"type": "call", "priority": "high", "contact_id": "con_abc123", "note": "Follow up on proposal"}"#,
    notes: Some("Requires master API key. Internally wraps single task in bulk_create."),
};

pub const TASKS_BULK_CREATE: OperationDoc = OperationDoc {
    operation: "tasks.bulk-create",
    category: "tasks",
    description: "Bulk create multiple tasks",
    endpoint: "POST /tasks/bulk_create",
    method: "POST",
    requires_id: false,
    parameters: &[ParamDoc {
        name: "tasks",
        param_type: "array",
        required: true,
        description: "Array of task objects",
    }],
    example_data: r#"{"tasks": [{"type": "call", "contact_id": "con_abc", "note": "Call John"}]}"#,
    notes: None,
};

pub const TASKS_SEARCH: OperationDoc = OperationDoc {
    operation: "tasks.search",
    category: "tasks",
    description: "Search for tasks",
    endpoint: "POST /tasks/search",
    method: "POST",
    requires_id: false,
    parameters: &[
        ParamDoc {
            name: "user_ids",
            param_type: "array",
            required: false,
            description: "Filter by assigned users",
        },
        ParamDoc {
            name: "type",
            param_type: "string",
            required: false,
            description: "Filter by task type",
        },
        ParamDoc {
            name: "completed",
            param_type: "boolean",
            required: false,
            description: "Filter by completion status",
        },
        ParamDoc {
            name: "page",
            param_type: "integer",
            required: false,
            description: "Page number",
        },
        ParamDoc {
            name: "per_page",
            param_type: "integer",
            required: false,
            description: "Results per page",
        },
    ],
    example_data: r#"{"completed": false, "per_page": 25}"#,
    notes: None,
};

// ============================================================================
// CALLS OPERATIONS
// ============================================================================

pub const CALLS_CREATE: OperationDoc = OperationDoc {
    operation: "calls.create",
    category: "calls",
    description: "Create a call record",
    endpoint: "POST /phone_calls",
    method: "POST",
    requires_id: false,
    parameters: &[
        ParamDoc {
            name: "contact_id",
            param_type: "string",
            required: true,
            description: "Contact ID",
        },
        ParamDoc {
            name: "user_id",
            param_type: "string",
            required: false,
            description: "User who made the call",
        },
        ParamDoc {
            name: "disposition",
            param_type: "string",
            required: false,
            description: "Call disposition",
        },
        ParamDoc {
            name: "duration",
            param_type: "integer",
            required: false,
            description: "Call duration in seconds",
        },
        ParamDoc {
            name: "note",
            param_type: "string",
            required: false,
            description: "Call notes",
        },
        ParamDoc {
            name: "called_at",
            param_type: "string",
            required: false,
            description: "Call timestamp (ISO 8601)",
        },
    ],
    example_data: r#"{"contact_id": "con_abc123", "disposition": "connected", "duration": 300, "note": "Discussed pricing"}"#,
    notes: Some("Requires master API key."),
};

pub const CALLS_SEARCH: OperationDoc = OperationDoc {
    operation: "calls.search",
    category: "calls",
    description: "Search for call records",
    endpoint: "GET /phone_calls/search",
    method: "GET",
    requires_id: false,
    parameters: &[],
    example_data: r#"{}"#,
    notes: Some("Requires master API key."),
};

pub const CALLS_UPDATE: OperationDoc = OperationDoc {
    operation: "calls.update",
    category: "calls",
    description: "Update a call record",
    endpoint: "PUT /phone_calls/{id}",
    method: "PUT",
    requires_id: true,
    parameters: &[
        ParamDoc {
            name: "disposition",
            param_type: "string",
            required: false,
            description: "Updated disposition",
        },
        ParamDoc {
            name: "duration",
            param_type: "integer",
            required: false,
            description: "Updated duration",
        },
        ParamDoc {
            name: "note",
            param_type: "string",
            required: false,
            description: "Updated notes",
        },
    ],
    example_data: r#"{"note": "Updated: Customer agreed to schedule demo"}"#,
    notes: Some("Requires --id flag with call record ID. Requires master API key."),
};

// ============================================================================
// MISC OPERATIONS
// ============================================================================

pub const MISC_HEALTH: OperationDoc = OperationDoc {
    operation: "misc.health",
    category: "misc",
    description: "Test API key validity and connectivity",
    endpoint: "GET /auth/health",
    method: "GET",
    requires_id: false,
    parameters: &[],
    example_data: r#"{}"#,
    notes: Some("Returns {\"is_logged_in\": true} on success. Use to verify API key before other operations."),
};

pub const MISC_USAGE: OperationDoc = OperationDoc {
    operation: "misc.usage",
    category: "misc",
    description: "View API usage statistics and rate limits",
    endpoint: "POST /usage_stats/api_usage_stats",
    method: "POST",
    requires_id: false,
    parameters: &[],
    example_data: r#"{}"#,
    notes: Some("Requires master API key. Shows usage per endpoint and remaining rate limits."),
};

pub const MISC_USERS: OperationDoc = OperationDoc {
    operation: "misc.users",
    category: "misc",
    description: "List all users in your team",
    endpoint: "GET /users/search",
    method: "GET",
    requires_id: false,
    parameters: &[],
    example_data: r#"{}"#,
    notes: Some("Requires master API key."),
};

pub const MISC_EMAIL_ACCOUNTS: OperationDoc = OperationDoc {
    operation: "misc.email-accounts",
    category: "misc",
    description: "List email accounts linked to your team",
    endpoint: "GET /email_accounts",
    method: "GET",
    requires_id: false,
    parameters: &[],
    example_data: r#"{}"#,
    notes: None,
};

pub const MISC_LISTS: OperationDoc = OperationDoc {
    operation: "misc.lists",
    category: "misc",
    description: "List all labels/lists in your account",
    endpoint: "GET /labels",
    method: "GET",
    requires_id: false,
    parameters: &[],
    example_data: r#"{}"#,
    notes: None,
};

pub const MISC_CUSTOM_FIELDS: OperationDoc = OperationDoc {
    operation: "misc.custom-fields",
    category: "misc",
    description: "List all custom fields",
    endpoint: "GET /fields",
    method: "GET",
    requires_id: false,
    parameters: &[],
    example_data: r#"{}"#,
    notes: Some("Requires master API key. Returns both standard and custom fields."),
};

pub const MISC_CREATE_CUSTOM_FIELD: OperationDoc = OperationDoc {
    operation: "misc.create-custom-field",
    category: "misc",
    description: "Create a new custom field",
    endpoint: "POST /fields",
    method: "POST",
    requires_id: false,
    parameters: &[
        ParamDoc {
            name: "name",
            param_type: "string",
            required: true,
            description: "Field name",
        },
        ParamDoc {
            name: "type",
            param_type: "string",
            required: true,
            description: "Field type (text, number, dropdown, etc.)",
        },
        ParamDoc {
            name: "modality",
            param_type: "string",
            required: true,
            description: "'contact', 'account', or 'opportunity'",
        },
    ],
    example_data: r#"{"name": "Customer Tier", "type": "dropdown", "modality": "account"}"#,
    notes: Some("Requires master API key."),
};

pub const MISC_FIELDS: OperationDoc = OperationDoc {
    operation: "misc.fields",
    category: "misc",
    description: "List all available fields",
    endpoint: "GET /fields",
    method: "GET",
    requires_id: false,
    parameters: &[],
    example_data: r#"{}"#,
    notes: None,
};

/// Cost/side-effect class of an operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpKind {
    /// Read-only and credit-free: safe to retry.
    Read,
    /// May consume Apollo credits.
    Credit,
    /// Creates or changes data in Apollo.
    Write,
}

pub fn op_kind(doc: &OperationDoc) -> OpKind {
    match doc.operation {
        "enrichment.people"
        | "enrichment.people-bulk"
        | "enrichment.organization"
        | "enrichment.organization-bulk"
        | "search.people"
        | "search.organizations"
        | "search.news" => OpKind::Credit,
        "search.people-api" | "contacts.search" | "accounts.search" | "deals.list"
        | "sequences.search" | "tasks.search" | "misc.usage" => OpKind::Read,
        _ if doc.method == "GET" => OpKind::Read,
        _ => OpKind::Write,
    }
}

/// Whether the operation accepts `page`, i.e. supports `--all`.
pub fn is_paginated(doc: &OperationDoc) -> bool {
    doc.parameters.iter().any(|p| p.name == "page")
}

// ============================================================================
// REGISTRY
// ============================================================================

/// All available operation documentation.
pub const ALL_OPERATIONS: &[&OperationDoc] = &[
    // Enrichment
    &ENRICHMENT_PEOPLE,
    &ENRICHMENT_PEOPLE_BULK,
    &ENRICHMENT_ORGANIZATION,
    &ENRICHMENT_ORGANIZATION_BULK,
    // Search
    &SEARCH_PEOPLE,
    &SEARCH_PEOPLE_API,
    &SEARCH_ORGANIZATIONS,
    &SEARCH_JOB_POSTINGS,
    &SEARCH_ORGANIZATION_INFO,
    &SEARCH_NEWS,
    // Contacts
    &CONTACTS_CREATE,
    &CONTACTS_GET,
    &CONTACTS_UPDATE,
    &CONTACTS_SEARCH,
    &CONTACTS_BULK_CREATE,
    &CONTACTS_BULK_UPDATE,
    &CONTACTS_BULK_STAGE_UPDATE,
    &CONTACTS_BULK_OWNER_UPDATE,
    &CONTACTS_STAGES,
    // Accounts
    &ACCOUNTS_CREATE,
    &ACCOUNTS_GET,
    &ACCOUNTS_UPDATE,
    &ACCOUNTS_SEARCH,
    &ACCOUNTS_BULK_CREATE,
    &ACCOUNTS_BULK_UPDATE,
    &ACCOUNTS_BULK_OWNER_UPDATE,
    &ACCOUNTS_STAGES,
    // Deals
    &DEALS_CREATE,
    &DEALS_LIST,
    &DEALS_GET,
    &DEALS_UPDATE,
    &DEALS_STAGES,
    // Sequences
    &SEQUENCES_SEARCH,
    &SEQUENCES_ACTIVATE,
    &SEQUENCES_ADD_CONTACTS,
    &SEQUENCES_UPDATE_STATUS,
    &SEQUENCES_EMAILS,
    &SEQUENCES_EMAIL_STATS,
    // Tasks
    &TASKS_CREATE,
    &TASKS_BULK_CREATE,
    &TASKS_SEARCH,
    // Calls
    &CALLS_CREATE,
    &CALLS_SEARCH,
    &CALLS_UPDATE,
    // Misc
    &MISC_HEALTH,
    &MISC_USAGE,
    &MISC_USERS,
    &MISC_EMAIL_ACCOUNTS,
    &MISC_LISTS,
    &MISC_CUSTOM_FIELDS,
    &MISC_CREATE_CUSTOM_FIELD,
    &MISC_FIELDS,
];

/// Get documentation for a specific operation.
pub fn get_operation_doc(operation: &str) -> Option<&'static OperationDoc> {
    ALL_OPERATIONS
        .iter()
        .find(|doc| doc.operation == operation)
        .copied()
}

/// Get all operations in a specific category.
pub fn get_operations_by_category(category: &str) -> Vec<&'static OperationDoc> {
    ALL_OPERATIONS
        .iter()
        .filter(|doc| doc.category == category)
        .copied()
        .collect()
}

/// Get all available categories.
#[allow(dead_code)]
pub fn get_categories() -> Vec<&'static str> {
    vec![
        "enrichment",
        "search",
        "contacts",
        "accounts",
        "deals",
        "sequences",
        "tasks",
        "calls",
        "misc",
    ]
}

/// Format operation documentation as text for CLI output.
pub fn format_operation_text(doc: &OperationDoc) -> String {
    let mut output = String::new();

    // Header
    output.push_str(&format!("{} - {}\n\n", doc.operation, doc.description));

    // Endpoint
    output.push_str(&format!("ENDPOINT: {}\n", doc.endpoint));
    let cost = match op_kind(doc) {
        OpKind::Read => "read-only",
        OpKind::Credit => "may consume Apollo credits",
        OpKind::Write => "creates or changes data",
    };
    output.push_str(&format!("EFFECT:   {} (preview with --dry-run)\n\n", cost));

    // Parameters
    if !doc.parameters.is_empty() {
        output.push_str("PARAMETERS:\n");
        for param in doc.parameters {
            let req_marker = if param.required {
                "[REQUIRED]"
            } else {
                "[optional]"
            };
            output.push_str(&format!(
                "  {:20} {:10} {:10} {}\n",
                param.name, param.param_type, req_marker, param.description
            ));
        }
        output.push('\n');
    }

    // Example
    output.push_str("EXAMPLE:\n");
    output.push_str(&format!(
        "  apollo exec {} --data '{}'\n",
        doc.operation, doc.example_data
    ));

    // Notes
    if let Some(notes) = doc.notes {
        output.push_str(&format!("\nNOTE: {}\n", notes));
    }

    output
}

/// Format operation documentation as JSON for programmatic consumption.
pub fn format_operation_json(doc: &OperationDoc) -> serde_json::Value {
    let params: Vec<serde_json::Value> = doc
        .parameters
        .iter()
        .map(|p| {
            serde_json::json!({
                "name": p.name,
                "type": p.param_type,
                "required": p.required,
                "description": p.description
            })
        })
        .collect();

    let required_params: Vec<&str> = doc
        .parameters
        .iter()
        .filter(|p| p.required)
        .map(|p| p.name)
        .collect();

    let optional_params: Vec<&str> = doc
        .parameters
        .iter()
        .filter(|p| !p.required)
        .map(|p| p.name)
        .collect();

    serde_json::json!({
        "operation": doc.operation,
        "category": doc.category,
        "description": doc.description,
        "endpoint": doc.endpoint,
        "method": doc.method,
        "requires_id": doc.requires_id,
        "credit_consuming": op_kind(doc) == OpKind::Credit,
        "mutating": op_kind(doc) == OpKind::Write,
        "paginated": is_paginated(doc),
        "parameters": params,
        "required_params": required_params,
        "optional_params": optional_params,
        "example": {
            "command": format!("apollo exec {} --data '{}'", doc.operation, doc.example_data),
            "data": doc.example_data
        },
        "notes": doc.notes
    })
}

/// Generate JSON Schema for an operation's input.
pub fn generate_json_schema(doc: &OperationDoc) -> serde_json::Value {
    let mut properties = serde_json::Map::new();
    let mut required = Vec::new();

    for param in doc.parameters {
        let json_type = match param.param_type {
            "string" => "string",
            "integer" => "integer",
            "number" => "number",
            "boolean" => "boolean",
            "array" => "array",
            _ => "string",
        };

        let mut prop = serde_json::json!({
            "type": json_type,
            "description": param.description
        });

        if param.param_type == "array" {
            prop["items"] = serde_json::json!({"type": "string"});
        }

        properties.insert(param.name.to_string(), prop);

        if param.required {
            required.push(param.name);
        }
    }

    serde_json::json!({
        "$schema": "http://json-schema.org/draft-07/schema#",
        "title": doc.operation,
        "description": doc.description,
        "type": "object",
        "required": required,
        "properties": properties
    })
}
