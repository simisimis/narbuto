# Operations Runbook

## Health checks
```bash
curl -i http://<host>:<port>/health
curl -s http://<host>:<port>/metrics | head
```

Expected:
- `/health` returns `200` with `ok` (or JSON when `Accept: application/json`)
- `/metrics` returns Prometheus text output

## Common failure modes

### 1) Journal shows "Posts are coming soon"
Likely causes:
- Startup sync failed (GitHub unavailable, bad token, invalid front matter)
- Cache is empty and no successful refresh yet

Checks:
- Inspect app logs for `startup content sync failed` or refresh warnings
- Confirm `CONTENT_REPOSITORY`, `CONTENT_BRANCH`, `CONTENT_PATH`
- If private or rate-limited, set `CONTENT_GITHUB_TOKEN`

### 2) Content not updating
Likely causes:
- Refresh timeout/retries exhausted
- Refresh interval too large

Checks:
- Inspect logs for `content refresh attempt timed out` / `RefreshExhausted`
- Tune:
  - `REFRESH_TIMEOUT_SECONDS`
  - `REFRESH_RETRY_LIMIT`
  - `REFRESH_INTERVAL_SECONDS`

### 3) Only some posts appear
Likely causes:
- Invalid metadata in one or more project documents
- Invalid status/date/slug/tags in front matter

Checks:
- Validate front matter against `docs/content-repo-contract.md`
- App skips invalid docs when at least one valid post exists

### 4) Theme toggle appears broken
Likely causes:
- Browser blocks localStorage
- CSP or script stripping in an upstream proxy/template

Checks:
- Verify page HTML contains `narbuto.theme` script
- Open browser dev tools and check localStorage/script errors

## Safe rollback behavior
- On refresh failures, app serves last good in-memory cache (stale-while-revalidate).
- Restart only if process is unhealthy; restart alone does not fix bad source content.
