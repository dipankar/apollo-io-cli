# apollo-io-cli

A command-line interface to the Apollo.io REST API that returns JSON for every command, so AI agents and scripts can drive prospecting and CRM workflows.

Unofficial. Not affiliated with or endorsed by Apollo.io.

[![crates.io](https://img.shields.io/crates/v/apollo-io-cli.svg)](https://crates.io/crates/apollo-io-cli)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

## Why

- **52 operations in 9 groups**: enrichment, search, contacts, accounts, deals, sequences, tasks, calls and misc (see the table below).
- **Two interfaces**: human-style subcommands (`apollo contacts create`) and a single agent-style `apollo exec <group>.<action>`.
- **JSON in, JSON out**: request bodies via `--data` or stdin; responses and errors are JSON, with documented exit codes.
- **Safe with credits and rate limits**: `--dry-run` shows the exact request without sending it; 429s are retried honouring `Retry-After`; credit-consuming and write calls are never retried after a server error.
- **Self-describing**: `apollo operations`, `apollo docs <operation>` and `apollo schema <operation>` list operations, parameters and JSON Schemas.
- **Man pages** for every command group in `man/`.

## Install

```bash
# From crates.io (installs the `apollo` binary)
cargo install apollo-io-cli

# Latest from GitHub
cargo install --git https://github.com/dipankar/apollo-io-cli
```

Build from source:

```bash
git clone https://github.com/dipankar/apollo-io-cli
cd apollo-io-cli
cargo build --release
# binary: target/release/apollo
```

## Quick start

```bash
# API key from Apollo.io: Settings > Integrations > API
export APOLLO_API_KEY="your_api_key_here"
# or store it in a 0600 config file: echo "$KEY" | apollo auth login
apollo auth status --check

# Preview a credit-consuming call without sending it (no key needed)
apollo search people --data '{"person_titles": ["CTO"]}' --dry-run

# Search for people
apollo search people --data '{"q_keywords": "software engineer", "person_titles": ["CTO", "VP Engineering"]}'

# Enrich a person by email
apollo enrichment people --data '{"email": "john@example.com"}'

# Same call through the agent-style interface
apollo exec enrichment.people --data '{"email": "john@example.com"}'

# List every operation
apollo operations
```

## Usage

### Subcommands (human-friendly)

Hierarchical commands grouped by API area:

```bash
apollo contacts create --data '{"first_name": "John"}'
apollo accounts search --data '{"q_keywords": "tech"}'
apollo enrichment organization --domain "example.com"
```

### `exec` (agent-friendly)

One command that takes an operation string, which is easier for agents to generate:

```bash
apollo exec contacts.create --data '{"first_name": "John"}'
apollo exec accounts.search --data '{"q_keywords": "tech"}'
apollo exec enrichment.organization --data '{"domain": "example.com"}'
```

### Stdin piping

Pipe JSON data from files or other commands:

```bash
cat contacts.json | apollo exec contacts.bulk-create
echo '{"email": "test@example.com"}' | apollo enrichment people
```

### All operations

| Category | Operation | Description |
|----------|-----------|-------------|
| **Enrichment** | `enrichment.people` | Enrich data for a single person |
| | `enrichment.people-bulk` | Enrich data for multiple people |
| | `enrichment.organization` | Enrich data for a single organization |
| | `enrichment.organization-bulk` | Enrich data for multiple organizations |
| **Search** | `search.people` | Search for people (consumes credits) |
| | `search.people-api` | Search for people (credit-free, master key) |
| | `search.organizations` | Search for organizations |
| | `search.job-postings` | Get job postings for an organization |
| | `search.organization-info` | Get complete organization info |
| | `search.news` | Search for news articles |
| **Contacts** | `contacts.create` | Create a new contact |
| | `contacts.get` | Get a contact by ID |
| | `contacts.update` | Update a contact |
| | `contacts.search` | Search for contacts |
| | `contacts.bulk-create` | Bulk create contacts |
| | `contacts.bulk-update` | Bulk update contacts |
| | `contacts.bulk-stage-update` | Update stage for multiple contacts |
| | `contacts.bulk-owner-update` | Update owner for multiple contacts |
| | `contacts.stages` | List all contact stages |
| **Accounts** | `accounts.create` | Create a new account |
| | `accounts.get` | Get an account by ID |
| | `accounts.update` | Update an account |
| | `accounts.search` | Search for accounts |
| | `accounts.bulk-create` | Bulk create accounts |
| | `accounts.bulk-update` | Bulk update accounts |
| | `accounts.bulk-owner-update` | Update owner for multiple accounts |
| | `accounts.stages` | List all account stages |
| **Deals*** | `deals.create` | Create a new deal |
| | `deals.list` | List all deals |
| | `deals.get` | Get a deal by ID |
| | `deals.update` | Update a deal |
| | `deals.stages` | List all deal stages |
| **Sequences** | `sequences.search` | Search for sequences |
| | `sequences.activate` | Activate a sequence |
| | `sequences.add-contacts` | Add contacts to a sequence |
| | `sequences.update-status` | Update contact status in a sequence |
| | `sequences.emails` | Search for outreach emails |
| | `sequences.email-stats` | Get email statistics |
| **Tasks** | `tasks.create` | Create a new task |
| | `tasks.bulk-create` | Bulk create tasks |
| | `tasks.search` | Search for tasks |
| **Calls*** | `calls.create` | Create a call record |
| | `calls.search` | Search for calls |
| | `calls.update` | Update a call record |
| **Misc** | `misc.health` | Test API key validity |
| | `misc.usage` | View API usage stats and rate limits |
| | `misc.users` | List all users |
| | `misc.email-accounts` | List email accounts |
| | `misc.lists` | List all labels/lists |
| | `misc.custom-fields` | List all custom fields |
| | `misc.create-custom-field` | Create a custom field |
| | `misc.fields` | List all available fields |

*Note: Deals use `/opportunities` internally; Calls use `/phone_calls` internally in the Apollo API.

### Global flags

| Flag | Env var | Default | Effect |
|------|---------|---------|--------|
| `--dry-run` | | off | Print the request (method, URL, body; API key redacted) plus `credit_consuming` / `mutating`, and exit without calling Apollo |
| `--timeout <SECS>` | `APOLLO_TIMEOUT` | 60 | Per-request timeout (connect timeout is 10s) |
| `--max-retries <N>` | `APOLLO_MAX_RETRIES` | 3 | Retries with exponential backoff and jitter; `0` disables |
| `--all` | | off | Follow `page` until the last page and merge result arrays (paginated searches only) |
| `--max-pages <N>` | | 10 | Upper bound for `--all`; `data.cli_pagination.truncated` says if pages remain |

Retry policy: HTTP 429 is retried for every operation, waiting for `Retry-After` when present (a wait over 60s fails immediately with `retry_after` in the error). 502/503/504 and timeouts are retried only for read-only, credit-free operations. Writes and credit-consuming calls (enrichment, `search.people`, `search.organizations`, `search.news`) are retried only when the request certainly was not processed (429 or connection refused). `apollo operations` marks each operation's `credit_consuming` and `mutating` flags.

`APOLLO_BASE_URL` overrides the API host (for proxies and tests).

### Output format

All responses are JSON:

```json
{
  "success": true,
  "data": { ... }
}
```

Errors are also JSON on stdout, with a non-zero exit code. `code` is the HTTP status for API errors (e.g. `"429"`) or one of `invalid_input`, `config_error`, `request_error`, `timeout`, `json_error`:

```json
{
  "success": false,
  "error": {
    "code": "invalid_input",
    "message": "Operation 'contacts.get' requires --id parameter",
    "hint": "Run 'apollo docs <operation>' for parameters, or 'apollo operations' for the list."
  }
}
```

| Exit code | Meaning |
|-----------|---------|
| 0 | Success |
| 1 | API or other error (4xx/5xx not listed below) |
| 2 | Usage error: bad arguments, invalid JSON, unknown operation, missing `--id` |
| 3 | Auth/config error: no API key, HTTP 401/403 |
| 4 | Not found (HTTP 404) |
| 5 | Rate limited (HTTP 429 after retries) |
| 6 | Network error or timeout |

### Authentication

The key is read from `APOLLO_API_KEY`, then from `~/.config/apollo-io-cli/config.json` (`$XDG_CONFIG_HOME` respected; override with `APOLLO_CONFIG`). `apollo auth login` writes that file with `0600` permissions, `apollo auth status` shows which source is used with the key redacted, and `apollo auth logout` deletes the file.

### Shell completions

```bash
apollo completions bash > ~/.local/share/bash-completion/completions/apollo   # also zsh, fish, powershell, elvish
```

### Man pages

```bash
./install-man.sh        # install the pre-generated pages from man/
man apollo
cargo run --example gen_manpages   # regenerate after changing commands
```

## Documentation

Full documentation (getting started, usage, agent integration, per-group reference) is in [`documentation/docs/`](documentation/docs/). Preview it locally with `mkdocs serve` from the `documentation/` directory. Apollo.io's own API reference is at [docs.apollo.io](https://docs.apollo.io/).

## Releasing

1. Move the `[Unreleased]` entries in `CHANGELOG.md` into a new `## [X.Y.Z] - YYYY-MM-DD` section.
2. Tag the release and push the tag: `git tag vX.Y.Z && git push origin vX.Y.Z`.
3. The release workflow builds the binaries and uses that CHANGELOG section as the GitHub Release notes. If the section is missing, the release job fails and the npm publish does not run.

## License

MIT. See [LICENSE](LICENSE).
