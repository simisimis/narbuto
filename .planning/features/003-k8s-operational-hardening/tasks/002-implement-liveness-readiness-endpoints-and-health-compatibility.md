---
type: task
feature_id: 003
feature_slug: k8s-operational-hardening
task_id: 002
task_slug: implement-liveness-readiness-endpoints-and-health-compatibility
status: completed
created: 2026-05-11
updated: 2026-05-12
---

# 002 Task: Implement liveness/readiness endpoints and health compatibility

## Objective
Add explicit probe endpoints in the web layer and preserve backward-compatible health behavior.

## Context links
- `../prd.md`
- `../tasks.md`

## Scope
- In:
  - Add `/livez` and `/readyz` handlers/routes
  - Wire endpoint responses to defined readiness model
  - Preserve or alias `/health` according to task 001 decisions
- Out:
  - Helm tuning values
  - Extended docs updates

## Step checklist
- [x] Add liveness route and handler.
- [x] Add readiness route and handler.
- [x] Update `/health` behavior for compatibility.
- [x] Keep response shape/status simple and predictable.

## Acceptance criteria
- `/livez` and `/readyz` are available and return expected status codes.
- `/health` remains backward-compatible per agreed behavior.
- Route-level behavior remains stable outside probe endpoints.

## Implementation notes
- Keep handlers thin; derive status from shared state.
- Avoid external blocking calls in probe handlers.

## Completion notes
- Added `/livez` and `/readyz` routes/handlers in `app/src/web/mod.rs`.
- `/readyz` uses shared `ProbeState` and returns `503` with `{"status":"not_ready"}` until ready, then `200` with `{"status":"ok"}`.
- `/health` remains backward-compatible and liveness-oriented, returning the same OK response as `/livez`.
- Introduced shared `AppState { cache, probes }` for thin handlers and no external calls.
- Updated integration test coverage in `app/tests/journal_filtering.rs` for `/livez`, `/readyz`, and `/health`.
