# Agent Integration

Apollo CLI is designed to be used by AI agents and automated systems. This guide covers best practices for integrating Apollo CLI with AI agents.

## Why Apollo CLI for Agents?

1. **Consistent Interface** — The `exec` command provides a uniform pattern for all operations
2. **JSON Output** — All responses are machine-readable JSON
3. **Predictable Errors** — Error responses follow a consistent schema
4. **Self-Documenting** — The `operations` command lists all available operations

## Basic Integration

### Listing Available Operations

First, discover what operations are available:

```bash
apollo operations
```

Response:

```json
{
  "success": true,
  "data": {
    "operations": [
      {
        "operation": "contacts.create",
        "endpoint": "POST /contacts",
        "description": "Create a new contact"
      },
      ...
    ]
  }
}
```

### Executing Operations

Use the `exec` command with the operation name:

```bash
apollo exec <operation> --data '<json>' [--id '<id>']
```

Examples:

```bash
apollo exec contacts.create --data '{"first_name": "John", "email": "john@example.com"}'
apollo exec contacts.get --id "abc123"
apollo exec search.people --data '{"q_keywords": "engineer"}'
```

## Agent Prompt Template

Here's a template for instructing an AI agent to use Apollo CLI:

```
You have access to the Apollo CLI tool for interacting with Apollo.io.

To list available operations:
$ apollo operations

To execute an operation:
$ apollo exec <operation> --data '<json>' [--id '<id>']

All responses are JSON with this structure:
- Success: {"success": true, "data": {...}}
- Error: {"success": false, "error": {"code": "...", "message": "..."}}

Operations that work with specific records require --id:
- contacts.get, contacts.update
- accounts.get, accounts.update
- deals.get, deals.update
- calls.update
- search.job-postings, search.organization-info
- sequences.email-stats
```

## Response Handling

### Checking Success

```python
import json
import subprocess

result = subprocess.run(
    ["apollo", "exec", "contacts.create", "--data", '{"first_name": "John"}'],
    capture_output=True,
    text=True
)

response = json.loads(result.stdout)

if response["success"]:
    contact = response["data"]["contact"]
    print(f"Created contact: {contact['id']}")
else:
    error = response["error"]
    print(f"Error: {error['message']}")
```

### Common Error Codes

| Code | Exit | Description |
|------|------|-------------|
| `invalid_input` | 2 | Invalid JSON, unknown operation or missing `--id` |
| `config_error` | 3 | Missing API key or unreadable config |
| `401` / `403` | 3 | Invalid credentials / insufficient permissions (master key) |
| `404` | 4 | Resource not found |
| `429` | 5 | Rate limit exceeded after retries; see `retry_after` |
| `request_error` / `timeout` | 6 | Network failure or timeout |
| other HTTP status | 1 | Other API errors |

Branch on the exit code, then read `error.hint` for a suggested fix.

## Operation Categories

### Read Operations (No Data Required)

```bash
apollo exec deals.list
apollo exec contacts.stages
apollo exec misc.users
apollo exec misc.usage
```

### Search Operations

```bash
apollo exec search.people --data '{"q_keywords": "engineer", "per_page": 25}'
apollo exec contacts.search --data '{"q_keywords": "john"}'
apollo exec accounts.search --data '{"q_keywords": "tech"}'
```

### Create Operations

```bash
apollo exec contacts.create --data '{"first_name": "John", "email": "john@example.com"}'
apollo exec accounts.create --data '{"name": "Acme Corp", "domain": "acme.com"}'
apollo exec deals.create --data '{"name": "Enterprise Deal", "amount": 50000}'
```

### Update Operations (Require --id)

```bash
apollo exec contacts.update --id "abc123" --data '{"first_name": "Johnny"}'
apollo exec accounts.update --id "def456" --data '{"name": "Acme Corporation"}'
apollo exec deals.update --id "ghi789" --data '{"amount": 75000}'
```

### Bulk Operations

```bash
apollo exec contacts.bulk-create --data '{"contacts": [...]}'
apollo exec accounts.bulk-update --data '{"accounts": [...]}'
```

## Best Practices

### 1. Always Parse JSON Responses

Never assume success. Always check the `success` field:

```bash
response=$(apollo exec contacts.create --data '{"first_name": "John"}')
if echo "$response" | jq -e '.success' > /dev/null; then
    echo "Success!"
else
    echo "Error: $(echo "$response" | jq -r '.error.message')"
fi
```

### 2. Handle Rate Limits

Check `misc.usage` to monitor rate limits:

```bash
apollo exec misc.usage
```

The CLI already retries 429 responses (honouring `Retry-After`, up to `--max-retries`, default 3). If it still exits with code 5, wait `error.retry_after` seconds before trying again.

### Preview Credit-Consuming and Write Calls

Add `--dry-run` to print the exact request (API key redacted) without sending it. The output includes `credit_consuming` and `mutating`, which `apollo operations` also reports for every operation:

```bash
apollo exec enrichment.people --data '{"email": "john@example.com"}' --dry-run
```

### 3. Use Specific Searches

Instead of broad searches, use specific filters:

```bash
# Good: Specific search
apollo exec search.people --data '{
  "person_titles": ["CTO"],
  "person_locations": ["San Francisco, CA"],
  "per_page": 10
}'

# Avoid: Overly broad search
apollo exec search.people --data '{"q_keywords": "engineer"}'
```

### 4. Validate Before Bulk Operations

Test with a single record before bulk operations:

```bash
# Test with one contact first
apollo exec contacts.create --data '{"first_name": "Test"}'

# Then proceed with bulk
apollo exec contacts.bulk-create --data '{"contacts": [...]}'
```

## MCP Server Integration

Apollo CLI can be wrapped as an MCP (Model Context Protocol) server for use with Claude and other AI assistants. See the [MCP documentation](https://modelcontextprotocol.io/) for details.
