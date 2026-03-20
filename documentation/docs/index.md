# Apollo CLI

**Agent-first Apollo.io CLI** — A powerful command-line interface for the Apollo.io API, designed for both humans and AI agents.

## Why Apollo CLI?

- **100% API Coverage** — All 49 Apollo.io API operations supported
- **Dual Interface** — Human-friendly subcommands AND agent-friendly `exec` command
- **JSON In, JSON Out** — All responses are valid JSON, including errors
- **Stdin Piping** — Pipe JSON data from files or other commands
- **Comprehensive Help** — Built-in examples for every command

## Quick Example

```bash
# Set your API key
export APOLLO_API_KEY="your_key"

# Search for people
apollo search people --data '{"q_keywords": "engineer", "person_titles": ["CTO"]}'

# Or use the agent-friendly exec command
apollo exec search.people --data '{"q_keywords": "engineer"}'
```

## Getting Started

Ready to get started? Check out the [Getting Started](getting-started.md) guide.

## API Coverage

| Category | Operations |
|----------|------------|
| Enrichment | 4 |
| Search | 5 |
| Contacts | 9 |
| Accounts | 8 |
| Deals | 5 |
| Sequences | 5 |
| Tasks | 3 |
| Calls | 3 |
| Miscellaneous | 7 |
| **Total** | **49** |

## For AI Agents

Apollo CLI is designed with AI agents in mind. The `exec` command provides a consistent interface that's easy to use programmatically:

```bash
apollo exec contacts.create --data '{"first_name": "John", "email": "john@example.com"}'
```

Learn more in the [Agent Integration](agent-integration.md) guide.
