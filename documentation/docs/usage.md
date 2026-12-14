# Usage Guide

Apollo CLI provides two interfaces: **subcommands** for human users and **exec** for programmatic use.

## Command Styles

### Subcommand Style

Hierarchical commands that are easy to discover and use:

```bash
apollo contacts create --data '{"first_name": "John"}'
apollo accounts search --data '{"q_keywords": "tech"}'
apollo deals list
```

Get help for any command:

```bash
apollo --help
apollo contacts --help
apollo contacts create --help
```

### Exec Style

A single command with an operation string — ideal for scripts and AI agents:

```bash
apollo exec contacts.create --data '{"first_name": "John"}'
apollo exec accounts.search --data '{"q_keywords": "tech"}'
apollo exec deals.list
```

List all available operations:

```bash
apollo operations
```

## Input Methods

### JSON Data Flag

Pass JSON directly with `--data` or `-d`:

```bash
apollo contacts create --data '{"first_name": "John", "last_name": "Doe"}'
```

### Stdin Piping

Pipe JSON from files or other commands:

```bash
# From a file
cat contact.json | apollo contacts create

# From echo
echo '{"first_name": "John"}' | apollo contacts create

# From another command
curl -s https://api.example.com/data | apollo contacts bulk-create
```

### Explicit Stdin

Use `-` to explicitly read from stdin:

```bash
apollo contacts create --data -
# Then type or paste your JSON and press Ctrl+D
```

## Output Format

All responses are JSON with a consistent structure:

### Success Response

```json
{
  "success": true,
  "data": {
    "contact": {
      "id": "abc123",
      "first_name": "John",
      "last_name": "Doe"
    }
  }
}
```

### Error Response

```json
{
  "success": false,
  "error": {
    "code": "invalid_input",
    "message": "Operation 'contacts.get' requires --id parameter"
  }
}
```

## Common Patterns

### Search with Filters

```bash
apollo search people --data '{
  "q_keywords": "software engineer",
  "person_titles": ["CTO", "VP Engineering"],
  "person_locations": ["San Francisco, CA"],
  "per_page": 10
}'
```

### Bulk Operations

```bash
apollo contacts bulk-create --data '{
  "contacts": [
    {"first_name": "John", "email": "john@example.com"},
    {"first_name": "Jane", "email": "jane@example.com"}
  ]
}'
```

### Operations Requiring IDs

Some operations require an `--id` parameter:

```bash
# Get a specific contact
apollo contacts get --id "abc123"

# Update a contact
apollo contacts update --id "abc123" --data '{"first_name": "Johnny"}'

# With exec style
apollo exec contacts.get --id "abc123"
```

### Chaining Commands

Use `jq` to process output and chain commands:

```bash
# Get contact ID and use it in another command
CONTACT_ID=$(apollo contacts search --data '{"q_keywords": "john"}' | jq -r '.data.contacts[0].id')
apollo contacts get --id "$CONTACT_ID"
```

## Exit Codes

| Code | Meaning |
|------|---------|
| 0 | Success |
| 1 | API or other error (4xx/5xx not listed below) |
| 2 | Usage error: bad arguments, invalid JSON, unknown operation, missing `--id` |
| 3 | Auth/config error: no API key, HTTP 401/403 |
| 4 | Not found (HTTP 404) |
| 5 | Rate limited (HTTP 429 after retries) |
| 6 | Network error or timeout |

The JSON error on stdout carries `code`, `message` and usually `hint`; 429 errors add `retry_after` (seconds) when Apollo sends `Retry-After`.

## Global Flags

| Flag | Default | Effect |
|------|---------|--------|
| `--dry-run` | off | Print the request that would be sent (API key redacted) and exit; needs no key and spends no credits |
| `--timeout <SECS>` | 60 | Per-request timeout |
| `--max-retries <N>` | 3 | Retries for 429 and transient failures; `0` disables |
| `--all` | off | Follow `page` to the last page and merge result arrays (paginated searches only) |
| `--max-pages <N>` | 10 | Upper bound for `--all` |

HTTP 429 is retried for every operation, honouring `Retry-After` (waits over 60s fail immediately). 502/503/504 and timeouts are retried only for read-only, credit-free operations; writes and credit-consuming calls are not, so they are never applied or charged twice.

## Environment Variables

| Variable | Description |
|----------|-------------|
| `APOLLO_API_KEY` | Your Apollo.io API key (takes precedence over the config file) |
| `APOLLO_CONFIG` | Config file path (default `~/.config/apollo-io-cli/config.json`) |
| `APOLLO_TIMEOUT` | Default for `--timeout` |
| `APOLLO_MAX_RETRIES` | Default for `--max-retries` |
| `APOLLO_BASE_URL` | Override the API base URL (proxies, tests) |
