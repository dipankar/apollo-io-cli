# API Reference

Apollo CLI provides 52 operations across 9 categories.

## Categories

| Category | Operations | Description |
|----------|------------|-------------|
| [Enrichment](enrichment.md) | 4 | Enrich people and organization data |
| [Search](search.md) | 6 | Search for people, organizations, and news |
| [Contacts](contacts.md) | 9 | Manage contacts |
| [Accounts](accounts.md) | 8 | Manage accounts |
| [Deals](deals.md) | 5 | Manage deals |
| [Sequences](sequences.md) | 6 | Manage sequences and emails |
| [Tasks](tasks.md) | 3 | Manage tasks |
| [Calls](calls.md) | 3 | Manage call records |
| [Miscellaneous](misc.md) | 8 | Users, fields, and settings |

## Quick Reference

### List All Operations

```bash
apollo operations
```

### Operation Naming Pattern

Operations follow the pattern `category.action`:

- `contacts.create` — Create a new contact
- `contacts.get` — Get a contact by ID
- `contacts.search` — Search for contacts
- `contacts.bulk-create` — Bulk create contacts

### Common Parameters

| Parameter | Used By | Description |
|-----------|---------|-------------|
| `--data`, `-d` | Operations with parameters | JSON request body; for GET operations it is sent as query parameters |
| `--id` | Get/Update operations | Resource ID |
| `--dry-run` | All API operations | Print the request without sending it |
| `--all`, `--max-pages` | Operations with a `page` parameter | Fetch and merge every page |

### Using with Exec

All operations can be called via `exec`:

```bash
apollo exec <operation> --data '<json>' [--id '<id>']
```
