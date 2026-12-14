# Getting Started

This guide will help you install and configure Apollo CLI.

## Prerequisites

- Rust 1.70 or later (for building from source)
- An Apollo.io account with API access
- Your Apollo.io API key

## Installation

### From crates.io

```bash
cargo install apollo-io-cli
```

### Build from Source

```bash
# Clone the repository
git clone https://github.com/dipankar/apollo-io-cli.git
cd apollo-io-cli

# Build the release binary
cargo build --release

# The binary is at ./target/release/apollo
# Optionally, copy it to your PATH
sudo cp ./target/release/apollo /usr/local/bin/
```

### Verify Installation

```bash
apollo --version
# Output: apollo 0.1.1
```

## Configuration

### API Key

Apollo CLI requires an API key to authenticate with Apollo.io. Set it as an environment variable:

```bash
export APOLLO_API_KEY="your_api_key_here"
```

Or store it in a config file written with `0600` permissions (the environment variable still wins when set):

```bash
echo "your_api_key_here" | apollo auth login
apollo auth status --check   # shows the key source (redacted) and calls /auth/health
```

!!! tip "Getting Your API Key"
    1. Log in to [Apollo.io](https://app.apollo.io/)
    2. Go to **Settings** > **Integrations** > **API**
    3. Click **Connect** to create a new API key
    4. Copy the key and set it as shown above

### Persistent Configuration

Add to your shell profile (`~/.bashrc`, `~/.zshrc`, etc.):

```bash
export APOLLO_API_KEY="your_api_key_here"
```

## Your First Command

Let's verify everything is working:

```bash
# Check API usage and rate limits
apollo misc usage
```

You should see a JSON response:

```json
{
  "success": true,
  "data": {
    "rate_limit_period": "minute",
    "rate_limit_limit": 50,
    "rate_limit_remaining": 49
  }
}
```

## Next Steps

- Learn about [Usage Patterns](usage.md)
- Explore the [API Reference](reference/index.md)
- Set up [Agent Integration](agent-integration.md)
