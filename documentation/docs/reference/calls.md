# Calls

Create, update, and search call records.

## calls.create

Create a call record.

### Command

=== "Subcommand"
    ```bash
    apollo calls create --data '<json>'
    ```

=== "Exec"
    ```bash
    apollo exec calls.create --data '<json>'
    ```

### Parameters

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `contact_id` | string | Yes | Contact ID |
| `user_id` | string | No | User who made the call |
| `disposition` | string | No | Call disposition |
| `duration` | integer | No | Call duration in seconds |
| `note` | string | No | Call notes |
| `called_at` | string | No | Call timestamp (ISO 8601) |

### Example

```bash
apollo calls create --data '{
  "contact_id": "con_abc123",
  "disposition": "connected",
  "duration": 300,
  "note": "Discussed pricing options"
}'
```

### Response

```json
{
  "success": true,
  "data": {
    "call": {
      "id": "call_xyz789",
      "contact_id": "con_abc123",
      "disposition": "connected",
      "duration": 300
    }
  }
}
```

---

## calls.search

Search for call records.

### Command

=== "Subcommand"
    ```bash
    apollo calls search
    ```

=== "Exec"
    ```bash
    apollo exec calls.search
    ```

### Example

```bash
apollo calls search
```

### Response

```json
{
  "success": true,
  "data": {
    "calls": [
      {
        "id": "call_abc",
        "contact_id": "con_123",
        "disposition": "connected",
        "duration": 180,
        "called_at": "2024-01-15T14:30:00Z"
      }
    ]
  }
}
```

---

## calls.update

Update a call record.

### Command

=== "Subcommand"
    ```bash
    apollo calls update --id "<call_id>" --data '<json>'
    ```

=== "Exec"
    ```bash
    apollo exec calls.update --id "<call_id>" --data '<json>'
    ```

### Parameters

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `--id` | string | Yes | Call record ID |
| `disposition` | string | No | Updated disposition |
| `duration` | integer | No | Updated duration |
| `note` | string | No | Updated notes |

### Example

```bash
apollo calls update --id "call_xyz789" --data '{
  "note": "Updated: Customer agreed to schedule demo"
}'
```
