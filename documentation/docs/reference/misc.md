# Miscellaneous

API usage, users, email accounts, lists, and custom fields.

## misc.usage

View API usage statistics and rate limits.

### Command

=== "Subcommand"
    ```bash
    apollo misc usage
    ```

=== "Exec"
    ```bash
    apollo exec misc.usage
    ```

### Example

```bash
apollo misc usage
```

### Response

```json
{
  "success": true,
  "data": {
    "rate_limit_period": "minute",
    "rate_limit_limit": 50,
    "rate_limit_remaining": 45,
    "rate_limit_reset": "2024-01-15T10:31:00Z"
  }
}
```

---

## misc.users

List all users in your team.

### Command

=== "Subcommand"
    ```bash
    apollo misc users
    ```

=== "Exec"
    ```bash
    apollo exec misc.users
    ```

### Example

```bash
apollo misc users
```

### Response

```json
{
  "success": true,
  "data": {
    "users": [
      {
        "id": "user_abc",
        "name": "John Doe",
        "email": "john@company.com",
        "role": "admin"
      }
    ]
  }
}
```

---

## misc.email-accounts

List email accounts linked to your team.

### Command

=== "Subcommand"
    ```bash
    apollo misc email-accounts
    ```

=== "Exec"
    ```bash
    apollo exec misc.email-accounts
    ```

### Example

```bash
apollo misc email-accounts
```

### Response

```json
{
  "success": true,
  "data": {
    "email_accounts": [
      {
        "id": "email_abc",
        "email": "sales@company.com",
        "type": "google"
      }
    ]
  }
}
```

---

## misc.lists

List all labels/lists in your account.

### Command

=== "Subcommand"
    ```bash
    apollo misc lists
    ```

=== "Exec"
    ```bash
    apollo exec misc.lists
    ```

### Example

```bash
apollo misc lists
```

### Response

```json
{
  "success": true,
  "data": {
    "labels": [
      {
        "id": "list_abc",
        "name": "Hot Leads",
        "count": 150
      }
    ]
  }
}
```

---

## misc.custom-fields

List all custom fields.

!!! warning "Master Key Required"
    This endpoint requires a master API key.

### Command

=== "Subcommand"
    ```bash
    apollo misc custom-fields
    ```

=== "Exec"
    ```bash
    apollo exec misc.custom-fields
    ```

### Example

```bash
apollo misc custom-fields
```

### Response

```json
{
  "success": true,
  "data": {
    "typed_custom_fields": [
      {
        "id": "cf_abc",
        "name": "Lead Source",
        "type": "dropdown"
      }
    ]
  }
}
```

---

## misc.create-custom-field

Create a new custom field.

### Command

=== "Subcommand"
    ```bash
    apollo misc create-custom-field --data '<json>'
    ```

=== "Exec"
    ```bash
    apollo exec misc.create-custom-field --data '<json>'
    ```

### Parameters

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `name` | string | Yes | Field name |
| `type` | string | Yes | Field type |
| `modality` | string | Yes | "contact", "account", or "deal" |

### Example

```bash
apollo misc create-custom-field --data '{
  "name": "Customer Tier",
  "type": "dropdown",
  "modality": "account"
}'
```

---

## misc.fields

List all available fields.

### Command

=== "Subcommand"
    ```bash
    apollo misc fields
    ```

=== "Exec"
    ```bash
    apollo exec misc.fields
    ```

### Example

```bash
apollo misc fields
```

### Response

```json
{
  "success": true,
  "data": {
    "fields": [
      {
        "name": "first_name",
        "type": "string",
        "modality": "contact"
      },
      {
        "name": "email",
        "type": "string",
        "modality": "contact"
      }
    ]
  }
}
```
