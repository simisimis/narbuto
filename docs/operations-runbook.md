# Operations Runbook

## Probe checks
```bash
curl -i http://<host>:<port>/livez
curl -i http://<host>:<port>/readyz
curl -i http://<host>:<port>/health
curl -s http://<host>:<port>/metrics | head
```

Expected:
- `/livez` returns `200` with `ok` (`{"status":"ok"}` for JSON accept header)
- `/readyz` returns `503` until first successful content sync, then `200`
- `/health` remains backward-compatible and liveness-oriented (`200` while process is alive)
- `/metrics` returns Prometheus text output

## Helm tuning defaults and guidance

Current safe defaults (`infra/helm/narbuto/values.yaml`):
- Readiness: `/readyz`, `initialDelaySeconds: 5`, `periodSeconds: 10`, `timeoutSeconds: 2`, `failureThreshold: 6`
- Liveness: `/livez`, `initialDelaySeconds: 30`, `periodSeconds: 20`, `timeoutSeconds: 2`, `failureThreshold: 3`
- Refresh: `refreshIntervalSeconds: 300`, `refreshTimeoutSeconds: 10`, `refreshRetryLimit: 3`

Recommendations:
- If cold starts are slow, raise readiness `initialDelaySeconds` and/or `failureThreshold`.
- If pods restart too aggressively, increase liveness `initialDelaySeconds` first.
- Keep readiness stricter than liveness to avoid serving before first sync.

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

## Final readiness and rollback guidance
- On refresh failures, app serves last good in-memory cache (stale-while-revalidate).
- `/readyz` does not flap to failed after initial readiness because stale cache remains serviceable.
- Restart only if liveness fails; restart alone does not fix bad source content.
- Fast rollback: revert Helm values for probe timings/paths and refresh knobs to last known good release.
- During rollback validation, confirm `/livez`, `/readyz`, `/health`, and refresh log behavior before resuming rollout.

## CI Docker publish workflow (GitHub Actions)

Workflow file: `.github/workflows/ci.yml`

Setup requirements:
- Repository secret `DOCKERHUB_USERNAME`: your Docker Hub username (for this repo: user account namespace).
- Repository secret `DOCKERHUB_TOKEN`: Docker Hub access token with push permissions.
- Docker repository name is derived from GitHub repo name automatically (`github.event.repository.name`).

Published tags:
- `docker.io/<DOCKERHUB_USERNAME>/<repo>:<app-version-from-app/Cargo.toml>`
- `docker.io/<DOCKERHUB_USERNAME>/<repo>:latest`

Note on `latest`:
- `latest` is a mutable tag and is updated by a normal `docker push`; no force-push flag is needed.

Quick verification checklist:
1. Merge PR to `main`.
2. Confirm `CI` workflow starts on push to `main`.
3. Confirm `ci` job passes (`nix build .#narbuto`, `cargo build`, `cargo test`).
4. Confirm `publish` job runs only after `ci` succeeds.
5. Confirm both tags exist on Docker Hub (`:<version>` and `:latest`).
