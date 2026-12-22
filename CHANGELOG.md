# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- 52 Apollo.io API operations in 9 groups (enrichment, search, contacts, accounts, deals, sequences, tasks, calls, misc), available as subcommands and through `apollo exec <group>.<action>`.
- JSON in and out: request bodies via `--data` or stdin, JSON responses and errors, documented exit codes.
- `--dry-run` to preview a request without sending it.
- `apollo operations`, `apollo docs` and `apollo schema` to list operations, parameters and JSON Schemas.
- `apollo auth login` to store the API key in a 0600 config file.
- Man pages, shell completions and an npm package that installs the prebuilt binary.

### Changed

- Rate-limited (429) requests are retried honouring `Retry-After`; credit-consuming and write calls are never retried after a server error.
- Request timeouts and clearer authentication errors.

[Unreleased]: https://github.com/dipankar/apollo-io-cli/commits/main
