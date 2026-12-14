# Troubleshooting

Common issues and solutions for Apollo CLI.

## Authentication Errors

### Missing API Key

**Error:**
```json
{
  "success": false,
  "error": {
    "code": "config_error",
    "message": "Missing API key. Set the APOLLO_API_KEY environment variable or run 'apollo auth login'.",
    "hint": "Set APOLLO_API_KEY or run 'apollo auth login'."
  }
}
```

**Solution:**
Set your API key:
```bash
export APOLLO_API_KEY="your_api_key_here"
```

### Invalid API Key

**Error:**
```json
{
  "success": false,
  "error": {
    "code": "401",
    "message": "Invalid access credentials."
  }
}
```

**Solution:**

1. Verify your API key is correct
2. Check that the key hasn't expired
3. Ensure the key has the required permissions

---

## Permission Errors

### Master Key Required

**Error:**
```json
{
  "success": false,
  "error": {
    "code": "403",
    "message": "This endpoint requires a master API key."
  }
}
```

**Solution:**
Some endpoints require a master API key:

- `sequences.add-contacts`
- `sequences.emails`
- `misc.custom-fields`

Create a master key in Apollo.io: **Settings** > **Integrations** > **API** > Toggle "Set as master key"

---

## Input Errors

### Missing Required Parameter

**Error:**
```json
{
  "success": false,
  "error": {
    "code": "invalid_input",
    "message": "Operation 'contacts.get' requires --id parameter"
  }
}
```

**Solution:**
Include the required `--id` parameter:
```bash
apollo contacts get --id "con_abc123"
```

### Invalid JSON

**Error:**
```json
{
  "success": false,
  "error": {
    "code": "invalid_input",
    "message": "Invalid JSON: expected `:` at line 1 column 15"
  }
}
```

**Solution:**
Check your JSON syntax. Use a JSON validator or format your JSON:
```bash
echo '{"first_name": "John"}' | jq .
```

### Unknown Operation

**Error:**
```json
{
  "success": false,
  "error": {
    "code": "invalid_input",
    "message": "Unknown operation: 'contacts.delete'. Use 'apollo operations' to list available operations."
  }
}
```

**Solution:**
List available operations:
```bash
apollo operations
```

---

## Rate Limiting

### Rate Limit Exceeded

**Error:**
```json
{
  "success": false,
  "error": {
    "code": "429",
    "message": "Rate limit exceeded. Try again in 60 seconds.",
    "hint": "Rate limited by Apollo; retry after 60 seconds. Check limits with 'apollo misc usage'.",
    "retry_after": 60
  }
}
```

**Solution:**

The CLI exits with code 5 after retrying (by default 3 times, honouring `Retry-After` up to 60 seconds).

1. Wait for the rate limit to reset (`retry_after` seconds when present)
2. Check your current limits: `apollo misc usage`
3. Reduce request frequency
4. Consider upgrading your Apollo.io plan for higher limits

---

## Network Issues

### Connection Error

**Error:**
```json
{
  "success": false,
  "error": {
    "code": "request_error",
    "message": "error sending request for url (https://api.apollo.io/v1/...)"
  }
}
```

**Solution:**

1. Check your internet connection
2. Verify Apollo.io is accessible: `curl -I https://api.apollo.io`
3. Check for firewall or proxy issues

---

## Common Mistakes

### Using Stdin Without Data

If your command hangs, you might be waiting for stdin input:

```bash
# This hangs waiting for input:
apollo contacts create

# Use --data or pipe input:
apollo contacts create --data '{"first_name": "John"}'
echo '{"first_name": "John"}' | apollo contacts create
```

### Forgetting Quotes Around JSON

```bash
# Wrong - shell interprets special characters:
apollo contacts create --data {first_name: John}

# Correct - use single quotes:
apollo contacts create --data '{"first_name": "John"}'
```

### Wrong ID Format

Apollo IDs have specific formats. Make sure you're using the correct ID:

```bash
# Contact ID
apollo contacts get --id "con_abc123"

# Account ID
apollo accounts get --id "acc_def456"

# Deal ID
apollo deals get --id "deal_ghi789"
```

---

## Getting Help

### Built-in Help

```bash
apollo --help
apollo contacts --help
apollo contacts create --help
```

### List Operations

```bash
apollo operations
```

### Check Version

```bash
apollo --version
```

### Report Issues

If you encounter a bug, please report it:
[GitHub Issues](https://github.com/dipankar/apollo-io-cli/issues)
