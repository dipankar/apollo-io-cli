# Accounts

Create, update, search, and manage accounts in your Apollo database.

## accounts.create

Create a new account.

### Command

=== "Subcommand"
    ```bash
    apollo accounts create --data '<json>'
    ```

=== "Exec"
    ```bash
    apollo exec accounts.create --data '<json>'
    ```

### Parameters

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `name` | string | Yes | Account name |
| `domain` | string | No | Company domain |
| `owner_id` | string | No | Owner user ID |

### Example

```bash
apollo accounts create --data '{
  "name": "Acme Corporation",
  "domain": "acme.com"
}'
```

### Response

```json
{
  "success": true,
  "data": {
    "account": {
      "id": "acc_abc123",
      "name": "Acme Corporation",
      "domain": "acme.com"
    }
  }
}
```

---

## accounts.get

Get an account by ID.

### Command

=== "Subcommand"
    ```bash
    apollo accounts get --id "<account_id>"
    ```

=== "Exec"
    ```bash
    apollo exec accounts.get --id "<account_id>"
    ```

### Parameters

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `--id` | string | Yes | Account ID |

### Example

```bash
apollo accounts get --id "acc_abc123"
```

---

## accounts.update

Update an existing account.

### Command

=== "Subcommand"
    ```bash
    apollo accounts update --id "<account_id>" --data '<json>'
    ```

=== "Exec"
    ```bash
    apollo exec accounts.update --id "<account_id>" --data '<json>'
    ```

### Parameters

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `--id` | string | Yes | Account ID |
| `name` | string | No | Updated name |
| `domain` | string | No | Updated domain |

### Example

```bash
apollo accounts update --id "acc_abc123" --data '{
  "name": "Acme Corp International"
}'
```

---

## accounts.search

Search for accounts in your database.

### Command

=== "Subcommand"
    ```bash
    apollo accounts search --data '<json>'
    ```

=== "Exec"
    ```bash
    apollo exec accounts.search --data '<json>'
    ```

### Parameters

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `q_keywords` | string | No | Search keywords |
| `account_stage_ids` | array | No | Filter by stage IDs |
| `owner_ids` | array | No | Filter by owner IDs |
| `page` | integer | No | Page number |
| `per_page` | integer | No | Results per page |

### Example

```bash
apollo accounts search --data '{
  "q_keywords": "technology",
  "per_page": 25
}'
```

---

## accounts.bulk-create

Bulk create multiple accounts.

### Command

=== "Subcommand"
    ```bash
    apollo accounts bulk-create --data '<json>'
    ```

=== "Exec"
    ```bash
    apollo exec accounts.bulk-create --data '<json>'
    ```

### Parameters

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `accounts` | array | Yes | Array of account objects |

### Example

```bash
apollo accounts bulk-create --data '{
  "accounts": [
    {"name": "Company A", "domain": "companya.com"},
    {"name": "Company B", "domain": "companyb.com"}
  ]
}'
```

---

## accounts.bulk-update

Bulk update multiple accounts.

### Command

=== "Subcommand"
    ```bash
    apollo accounts bulk-update --data '<json>'
    ```

=== "Exec"
    ```bash
    apollo exec accounts.bulk-update --data '<json>'
    ```

### Parameters

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `accounts` | array | Yes | Array of account updates with IDs |

### Example

```bash
apollo accounts bulk-update --data '{
  "accounts": [
    {"id": "acc_abc", "name": "Updated Company A"},
    {"id": "acc_def", "name": "Updated Company B"}
  ]
}'
```

---

## accounts.bulk-owner-update

Update the owner for multiple accounts.

### Command

=== "Subcommand"
    ```bash
    apollo accounts bulk-owner-update --data '<json>'
    ```

=== "Exec"
    ```bash
    apollo exec accounts.bulk-owner-update --data '<json>'
    ```

### Parameters

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `account_ids` | array | Yes | Account IDs to update |
| `owner_id` | string | Yes | New owner user ID |

### Example

```bash
apollo accounts bulk-owner-update --data '{
  "account_ids": ["acc_abc", "acc_def"],
  "owner_id": "user_xyz"
}'
```

---

## accounts.stages

List all account stages.

### Command

=== "Subcommand"
    ```bash
    apollo accounts stages
    ```

=== "Exec"
    ```bash
    apollo exec accounts.stages
    ```

### Example

```bash
apollo accounts stages
```

### Response

```json
{
  "success": true,
  "data": {
    "account_stages": [
      {"id": "stage_prospect", "name": "Prospect"},
      {"id": "stage_customer", "name": "Customer"},
      {"id": "stage_churned", "name": "Churned"}
    ]
  }
}
```
