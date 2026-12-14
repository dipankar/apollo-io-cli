# AGENTS.md

Guidance for coding agents (and people) working in this repository. See also the shared [CONTRIBUTING.md](https://github.com/dipankar/.github/blob/main/CONTRIBUTING.md).

apollo-io-cli is an unofficial Rust CLI (binary `apollo`) for the Apollo.io REST API. It exposes 52 operations with JSON in and JSON out.

## Commands

There is no CI workflow for pushes or pull requests yet (see #5); `.github/workflows/release.yml` only builds release binaries for `v*` tags. Run these before opening a PR:

```sh
cargo build
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test                         # unit tests + tests/cli.rs (wiremock, no network)
cargo run --example gen_manpages   # regenerate man/ after changing CLI flags or help text
```

## Layout

- `src/main.rs`: entry point, subcommand dispatch, `auth` handling.
- `src/cli/commands.rs`: clap definitions (subcommands and global flags).
- `src/cli/docs.rs`: the operation registry (`ALL_OPERATIONS`: method, endpoint, parameters), `op_kind` (read / credit-consuming / write) and `is_paginated`.
- `src/cli/exec.rs`: turns an operation plus JSON input into a request; `--dry-run`, `--all` pagination.
- `src/cli/input.rs`: reads `--data` or stdin.
- `src/api/client.rs`: HTTP client, retries with backoff and `Retry-After`.
- `src/api/error.rs`: error type, exit codes, the JSON error envelope.
- `src/config.rs`: API key resolution (`APOLLO_API_KEY`, then the config file), `APOLLO_BASE_URL`, `APOLLO_CONFIG`.
- `tests/cli.rs`: end-to-end tests that run the binary against a `wiremock` server.
- `documentation/`: MkDocs site. `man/`: generated man pages.

## Conventions

- Output contract: success is `{"success": true, "data": ...}` on stdout. Exit codes: `0` ok, `1` general, `2` usage, `3` auth/config, `4` not found, `5` rate limited, `6` network/timeout.
- Known deviation from the shared CLI contract: errors are printed to **stdout** as `{"success": false, "error": {"code", "message", "hint"}}`, not to stderr, and API errors use the HTTP status as `code` (for example `"429"`). Don't change this in passing; it's being decided in https://github.com/dipankar/.github/discussions/3 (#2).
- A new operation needs an entry in `ALL_OPERATIONS` and, if it gets a grouped subcommand, a variant in `commands.rs` and a line in `dispatch` in `main.rs`. The test `every_subcommand_operation_exists` checks they line up.
- Retries depend on `op_kind`: credit-consuming and write operations are retried only when the request certainly wasn't processed (429, connection failure). Keep it that way so retries never spend credits twice.
- `--dry-run` must never need an API key or touch the network.
- Tests must not call the real Apollo API. Use `wiremock` and the `apollo_at`/`run` helpers in `tests/cli.rs`. Never commit API keys.

## What not to touch

- Version numbers in `Cargo.toml` and `.github/workflows/release.yml`: releases are done by the maintainer.
- `package.json`, `bin/` and `scripts/` (the npm shim): their future is being decided in https://github.com/dipankar/.github/discussions/4.
- `man/` by hand: regenerate it with the example above.

## Picking work

Open issues labelled [`agent-ready`](https://github.com/dipankar/apollo-io-cli/issues?q=is%3Aissue+is%3Aopen+label%3Aagent-ready) name the files involved and say what "done" means. All work is on the roadmap board: https://github.com/users/dipankar/projects/4. Comment on the issue to claim it before starting.
