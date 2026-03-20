# Search

Search for people, organizations, job postings, and news.

## search.people

Search for people in Apollo's database.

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
