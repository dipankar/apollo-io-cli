# API Reference

Apollo CLI provides 49 operations across 9 categories, covering 100% of the Apollo.io API.

## Categories

| Category | Operations | Description |
|----------|------------|-------------|
| [Enrichment](enrichment.md) | 4 | Enrich people and organization data |
| [Search](search.md) | 5 | Search for people, organizations, and news |
| [Contacts](contacts.md) | 9 | Manage contacts |
| [Accounts](accounts.md) | 8 | Manage accounts |
| [Deals](deals.md) | 5 | Manage deals |
| [Sequences](sequences.md) | 5 | Manage sequences and emails |
| [Tasks](tasks.md) | 3 | Manage tasks |
| [Calls](calls.md) | 3 | Manage call records |
| [Miscellaneous](misc.md) | 7 | Users, fields, and settings |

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
| `--data`, `-d` | All write operations | JSON data for the request |
| `--id` | Get/Update operations | Resource ID |

### Using with Exec

All operations can be called via `exec`:

```bash
apollo exec <operation> --data '<json>' [--id '<id>']
```
