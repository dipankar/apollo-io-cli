# Enrichment

Enrich people and organization data using Apollo.io's database.

## enrichment.people

Enrich data for a single person.

### Command

=== "Subcommand"
    ```bash
    apollo enrichment people --data '<json>'
    ```

=== "Exec"
    ```bash
    apollo exec enrichment.people --data '<json>'
    ```

### Parameters

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `email` | string | No* | Person's email address |
| `first_name` | string | No* | Person's first name |
| `last_name` | string | No* | Person's last name |
| `organization_name` | string | No | Company name |
| `domain` | string | No | Company domain |
| `linkedin_url` | string | No | LinkedIn profile URL |
| `reveal_personal_emails` | boolean | No | Include personal emails |
| `reveal_phone_number` | boolean | No | Include phone numbers |

*At least one identifier is required (email, name+company, or LinkedIn URL).

### Example

```bash
apollo enrichment people --data '{
  "email": "john.doe@example.com",
  "reveal_personal_emails": true,
  "reveal_phone_number": true
}'
```

### Response

```json
{
  "success": true,
  "data": {
    "person": {
      "id": "abc123",
      "first_name": "John",
      "last_name": "Doe",
      "title": "Software Engineer",
      "email": "john.doe@example.com",
      "organization": {
        "name": "Example Corp",
        "domain": "example.com"
      }
    }
  }
}
```

---

## enrichment.people-bulk

Enrich data for multiple people (up to 10 per request).

### Command

=== "Subcommand"
    ```bash
    apollo enrichment people-bulk --data '<json>'
    ```

=== "Exec"
    ```bash
    apollo exec enrichment.people-bulk --data '<json>'
    ```

### Parameters

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `details` | array | Yes | Array of person objects (max 10) |
| `reveal_personal_emails` | boolean | No | Include personal emails |
| `reveal_phone_number` | boolean | No | Include phone numbers |

### Example

```bash
apollo enrichment people-bulk --data '{
  "details": [
    {"email": "john@example.com"},
    {"email": "jane@example.com"},
    {"first_name": "Bob", "last_name": "Smith", "organization_name": "Acme"}
  ]
}'
```

### Response

```json
{
  "success": true,
  "data": {
    "matches": [
      {"person": {...}},
      {"person": {...}},
      {"person": {...}}
    ]
  }
}
```

---

## enrichment.organization

Enrich data for a single organization.

### Command

=== "Subcommand"
    ```bash
    apollo enrichment organization --domain "example.com"
    # or
    apollo enrichment organization --data '{"domain": "example.com"}'
    ```

=== "Exec"
    ```bash
    apollo exec enrichment.organization --data '{"domain": "example.com"}'
    ```

### Parameters

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `domain` | string | Yes | Company domain |

### Example

```bash
apollo enrichment organization --domain "openai.com"
```

### Response

```json
{
  "success": true,
  "data": {
    "organization": {
      "id": "org123",
      "name": "OpenAI",
      "domain": "openai.com",
      "industry": "Artificial Intelligence",
      "estimated_num_employees": 1500,
      "founded_year": 2015,
      "linkedin_url": "https://linkedin.com/company/openai"
    }
  }
}
```

---

## enrichment.organization-bulk

Enrich data for multiple organizations.

### Command

=== "Subcommand"
    ```bash
    apollo enrichment organization-bulk --data '<json>'
    ```

=== "Exec"
    ```bash
    apollo exec enrichment.organization-bulk --data '<json>'
    ```

### Parameters

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `domains` | array | Yes | Array of domain strings |

### Example

```bash
apollo enrichment organization-bulk --data '{
  "domains": ["openai.com", "anthropic.com", "google.com"]
}'
```

### Response

```json
{
  "success": true,
  "data": {
    "organizations": [
      {"organization": {...}},
      {"organization": {...}},
      {"organization": {...}}
    ]
  }
}
```
