# Local Development

## Prerequisites
- Rust toolchain (stable)
- Network access to GitHub (unless using a local mocked endpoint)

## Run
```bash
cd app
cargo run
```

Default bind: `127.0.0.1:8080`

## Useful env overrides
```bash
export CONTENT_REPOSITORY="owner/repo"
export CONTENT_BRANCH="main"
export CONTENT_PATH="projects"
export CONTENT_GITHUB_TOKEN="<token>" # optional, helps avoid API limits
export REFRESH_INTERVAL_SECONDS=300
export REFRESH_TIMEOUT_SECONDS=10
export REFRESH_RETRY_LIMIT=3
```

Then run:
```bash
cd app
cargo run
```

## Verify locally
```bash
curl -i http://127.0.0.1:8080/health
curl -s http://127.0.0.1:8080/journal | head
curl -s http://127.0.0.1:8080/metrics | head
```
