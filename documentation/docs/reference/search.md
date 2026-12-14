# Search

Search for people, organizations, job postings, and news.

## search.people

Search for people in Apollo's database. This endpoint consumes credits; preview the request with `--dry-run`, or use [`search.people-api`](#searchpeople-api) for credit-free prospecting.

### Command

=== "Subcommand"
    ```bash
    apollo search people --data '<json>'
    ```

=== "Exec"
    ```bash
    apollo exec search.people --data '<json>'
    ```

### Parameters

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `q_keywords` | string | No | Search keywords |
| `person_titles` | array | No | Job titles to filter |
| `person_locations` | array | No | Locations (e.g., "San Francisco, CA") |
| `person_seniorities` | array | No | Seniority levels |
| `organization_domains` | array | No | Company domains |
| `organization_locations` | array | No | Company locations |
| `page` | integer | No | Page number (default: 1) |
| `per_page` | integer | No | Results per page (default: 25) |

### Example

```bash
apollo search people --data '{
  "q_keywords": "software engineer",
  "person_titles": ["CTO", "VP Engineering"],
  "person_locations": ["San Francisco, CA", "New York, NY"],
  "per_page": 10
}'
```

### Response

```json
{
  "success": true,
  "data": {
    "people": [
      {
        "id": "abc123",
        "first_name": "John",
        "last_name": "Doe",
        "title": "CTO",
        "organization": {"name": "TechCorp"}
      }
    ],
    "pagination": {
      "page": 1,
      "per_page": 10,
      "total_entries": 150
    }
  }
}
```

---

## search.people-api

Search for people through Apollo's API-optimized people search. Does not consume credits, but requires a master API key and does not return emails or phone numbers (use `enrichment.people` afterwards). Apollo caps results at 50,000 records (100 per page, 500 pages).

### Command

=== "Subcommand"
    ```bash
    apollo search people-api --data '<json>'
    ```

=== "Exec"
    ```bash
    apollo exec search.people-api --data '<json>'
    ```

### Parameters

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `q_keywords` | string | No | Search keywords |
| `person_titles` | array | No | Job titles to filter |
| `person_locations` | array | No | Locations |
| `person_seniorities` | array | No | Seniority levels |
| `organization_domains` | array | No | Company domains |
| `page` | integer | No | Page number (default: 1) |
| `per_page` | integer | No | Results per page (max: 100) |

### Example

```bash
apollo search people-api --data '{
  "q_keywords": "software engineer",
  "person_titles": ["CTO"],
  "per_page": 100
}'

# Fetch up to 5 pages and merge the results
apollo search people-api --data '{"person_titles": ["CTO"], "per_page": 100}' --all --max-pages 5
```

---

## search.organizations

Search for organizations in Apollo's database.

### Command

=== "Subcommand"
    ```bash
    apollo search organizations --data '<json>'
    ```

=== "Exec"
    ```bash
    apollo exec search.organizations --data '<json>'
    ```

### Parameters

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `q_keywords` | string | No | Search keywords |
| `organization_locations` | array | No | Company locations |
| `organization_num_employees_ranges` | array | No | Employee count ranges |
| `organization_industry_tag_ids` | array | No | Industry filter IDs |
| `page` | integer | No | Page number |
| `per_page` | integer | No | Results per page |

### Example

```bash
apollo search organizations --data '{
  "q_keywords": "artificial intelligence",
  "organization_locations": ["San Francisco, CA"],
  "per_page": 10
}'
```

---

## search.job-postings

Get job postings for a specific organization.

### Command

=== "Subcommand"
    ```bash
    apollo search job-postings --id "<organization_id>"
    ```

=== "Exec"
    ```bash
    apollo exec search.job-postings --id "<organization_id>"
    ```

### Parameters

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `--id` | string | Yes | Organization ID |

### Example

```bash
apollo search job-postings --id "org_abc123"
```

### Response

```json
{
  "success": true,
  "data": {
    "job_postings": [
      {
        "title": "Senior Software Engineer",
        "location": "San Francisco, CA",
        "posted_at": "2024-01-15"
      }
    ]
  }
}
```

---

## search.organization-info

Get complete information about an organization.

### Command

=== "Subcommand"
    ```bash
    apollo search organization-info --id "<organization_id>"
    ```

=== "Exec"
    ```bash
    apollo exec search.organization-info --id "<organization_id>"
    ```

### Parameters

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `--id` | string | Yes | Organization ID |

### Example

```bash
apollo search organization-info --id "org_abc123"
```

---

## search.news

Search for news articles.

### Command

=== "Subcommand"
    ```bash
    apollo search news --data '<json>'
    ```

=== "Exec"
    ```bash
    apollo exec search.news --data '<json>'
    ```

### Parameters

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `q_keywords` | string | No | Search keywords |
| `organization_ids` | array | No | Filter by organization IDs |
| `page` | integer | No | Page number |
| `per_page` | integer | No | Results per page |

### Example

```bash
apollo search news --data '{
  "q_keywords": "funding",
  "per_page": 10
}'
```
