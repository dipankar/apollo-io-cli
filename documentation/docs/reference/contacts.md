# Contacts

Create, update, search, and manage contacts in your Apollo database.

## contacts.create

Create a new contact.

### Command

=== "Subcommand"
    ```bash
    apollo contacts create --data '<json>'
    ```

=== "Exec"
    ```bash
    apollo exec contacts.create --data '<json>'
    ```

### Parameters

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `first_name` | string | Yes | Contact's first name |
| `last_name` | string | No | Contact's last name |
| `email` | string | No | Email address |
| `title` | string | No | Job title |
| `organization_name` | string | No | Company name |
| `account_id` | string | No | Associated account ID |
| `owner_id` | string | No | Owner user ID |
| `label_names` | array | No | Labels to apply |

### Example

```bash
apollo contacts create --data '{
  "first_name": "John",
  "last_name": "Doe",
  "email": "john@example.com",
  "title": "Software Engineer",
  "organization_name": "Example Corp"
}'
```

### Response

```json
{
  "success": true,
  "data": {
    "contact": {
      "id": "con_abc123",
      "first_name": "John",
      "last_name": "Doe",
      "email": "john@example.com"
    }
  }
}
```

---

## contacts.get

Get a contact by ID.

### Command

=== "Subcommand"
    ```bash
    apollo contacts get --id "<contact_id>"
    ```

=== "Exec"
    ```bash
    apollo exec contacts.get --id "<contact_id>"
    ```

### Parameters

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `--id` | string | Yes | Contact ID |

### Example

```bash
apollo contacts get --id "con_abc123"
```

---

## contacts.update

Update an existing contact.

### Command

=== "Subcommand"
    ```bash
    apollo contacts update --id "<contact_id>" --data '<json>'
    ```

=== "Exec"
    ```bash
    apollo exec contacts.update --id "<contact_id>" --data '<json>'
    ```

### Parameters

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `--id` | string | Yes | Contact ID |
| `first_name` | string | No | Updated first name |
| `last_name` | string | No | Updated last name |
| `email` | string | No | Updated email |
| `title` | string | No | Updated title |

### Example

```bash
apollo contacts update --id "con_abc123" --data '{
  "title": "Senior Software Engineer"
}'
```

---

## contacts.search

Search for contacts in your database.

### Command

=== "Subcommand"
    ```bash
    apollo contacts search --data '<json>'
    ```

=== "Exec"
    ```bash
    apollo exec contacts.search --data '<json>'
    ```

### Parameters

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `q_keywords` | string | No | Search keywords |
| `contact_stage_ids` | array | No | Filter by stage IDs |
| `owner_ids` | array | No | Filter by owner IDs |
| `page` | integer | No | Page number |
| `per_page` | integer | No | Results per page |

### Example

```bash
apollo contacts search --data '{
  "q_keywords": "john",
  "per_page": 25
}'
```

---

## contacts.bulk-create

Bulk create multiple contacts.

### Command

=== "Subcommand"
    ```bash
    apollo contacts bulk-create --data '<json>'
    ```

=== "Exec"
    ```bash
    apollo exec contacts.bulk-create --data '<json>'
    ```

### Parameters

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `contacts` | array | Yes | Array of contact objects |

### Example

```bash
apollo contacts bulk-create --data '{
  "contacts": [
    {"first_name": "John", "email": "john@example.com"},
    {"first_name": "Jane", "email": "jane@example.com"}
  ]
}'
```

---

## contacts.bulk-update

Bulk update multiple contacts.

### Command

=== "Subcommand"
    ```bash
    apollo contacts bulk-update --data '<json>'
    ```

=== "Exec"
    ```bash
    apollo exec contacts.bulk-update --data '<json>'
    ```

### Parameters

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `contacts` | array | Yes | Array of contact updates with IDs |

### Example

```bash
apollo contacts bulk-update --data '{
  "contacts": [
    {"id": "con_abc", "title": "Manager"},
    {"id": "con_def", "title": "Director"}
  ]
}'
```

---

## contacts.bulk-stage-update

Update the stage for multiple contacts.

### Command

=== "Subcommand"
    ```bash
    apollo contacts bulk-stage-update --data '<json>'
    ```

=== "Exec"
    ```bash
    apollo exec contacts.bulk-stage-update --data '<json>'
    ```

### Parameters

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `contact_ids` | array | Yes | Contact IDs to update |
| `contact_stage_id` | string | Yes | New stage ID |

### Example

```bash
apollo contacts bulk-stage-update --data '{
  "contact_ids": ["con_abc", "con_def"],
  "contact_stage_id": "stage_qualified"
}'
```

---

## contacts.bulk-owner-update

Update the owner for multiple contacts.

### Command

=== "Subcommand"
    ```bash
    apollo contacts bulk-owner-update --data '<json>'
    ```

=== "Exec"
    ```bash
    apollo exec contacts.bulk-owner-update --data '<json>'
    ```

### Parameters

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `contact_ids` | array | Yes | Contact IDs to update |
| `owner_id` | string | Yes | New owner user ID |

### Example

```bash
apollo contacts bulk-owner-update --data '{
  "contact_ids": ["con_abc", "con_def"],
  "owner_id": "user_xyz"
}'
```

---

## contacts.stages

List all contact stages.

### Command

=== "Subcommand"
    ```bash
    apollo contacts stages
    ```

=== "Exec"
    ```bash
    apollo exec contacts.stages
    ```

### Example

```bash
apollo contacts stages
```

### Response

```json
{
  "success": true,
  "data": {
    "contact_stages": [
      {"id": "stage_cold", "name": "Cold"},
      {"id": "stage_warm", "name": "Warm"},
      {"id": "stage_hot", "name": "Hot"}
    ]
  }
}
```
