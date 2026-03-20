# Tasks

Create and manage tasks.

## tasks.create

Create a new task.

### Command

=== "Subcommand"
    ```bash
    apollo tasks create --data '<json>'
    ```

=== "Exec"
    ```bash
    apollo exec tasks.create --data '<json>'
    ```

### Parameters

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `type` | string | Yes | Task type (e.g., "call", "email", "other") |
| `priority` | string | No | Priority level |
| `due_at` | string | No | Due date (ISO 8601) |
| `contact_id` | string | No | Associated contact ID |
| `account_id` | string | No | Associated account ID |
| `user_id` | string | No | Assigned user ID |
| `note` | string | No | Task description |

### Example

```bash
apollo tasks create --data '{
  "type": "call",
  "priority": "high",
  "contact_id": "con_abc123",
  "due_at": "2024-01-20T10:00:00Z",
  "note": "Follow up on proposal"
}'
```

### Response

```json
{
  "success": true,
  "data": {
    "task": {
      "id": "task_xyz789",
      "type": "call",
      "priority": "high",
      "due_at": "2024-01-20T10:00:00Z"
    }
  }
}
```

---

## tasks.bulk-create

Bulk create multiple tasks.

### Command

=== "Subcommand"
    ```bash
    apollo tasks bulk-create --data '<json>'
    ```

=== "Exec"
    ```bash
    apollo exec tasks.bulk-create --data '<json>'
    ```

### Parameters

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `tasks` | array | Yes | Array of task objects |

### Example

```bash
apollo tasks bulk-create --data '{
  "tasks": [
    {"type": "call", "contact_id": "con_abc", "note": "Call John"},
    {"type": "email", "contact_id": "con_def", "note": "Send proposal"}
  ]
}'
```

---

## tasks.search

Search for tasks.

### Command

=== "Subcommand"
    ```bash
    apollo tasks search --data '<json>'
    ```

=== "Exec"
    ```bash
    apollo exec tasks.search --data '<json>'
    ```

### Parameters

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `user_ids` | array | No | Filter by assigned users |
| `type` | string | No | Filter by task type |
| `completed` | boolean | No | Filter by completion status |
| `page` | integer | No | Page number |
| `per_page` | integer | No | Results per page |

### Example

```bash
apollo tasks search --data '{
  "completed": false,
  "per_page": 25
}'
```

### Response

```json
{
  "success": true,
  "data": {
    "tasks": [
      {
        "id": "task_abc",
        "type": "call",
        "note": "Follow up call",
        "due_at": "2024-01-20T10:00:00Z",
        "completed": false
      }
    ]
  }
}
```
