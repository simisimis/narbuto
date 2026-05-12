---
type: task
feature_id: 003
feature_slug: k8s-operational-hardening
task_id: 004
task_slug: add-regression-tests-for-probe-behavior-and-rollout-safety
status: completed
created: 2026-05-11
updated: 2026-05-12
---

# 004 Task: Add regression tests for probe behavior and rollout safety

## Objective
Add test coverage that validates probe endpoint semantics and guards against regressions affecting rollout safety.

## Context links
- `../prd.md`
- `../tasks.md`

## Scope
- In:
  - Add/extend integration tests for `/livez`, `/readyz`, and `/health`
  - Verify expected behavior before and after content sync scenarios (as applicable)
  - Keep existing route behavior assertions passing
- Out:
  - Load/performance testing

## Step checklist
- [x] Add route tests for liveness endpoint behavior.
- [x] Add route tests for readiness endpoint behavior.
- [x] Add compatibility checks for `/health` behavior.
- [x] Run targeted and full test suites.

## Acceptance criteria
- Probe endpoint behavior is covered with passing tests.
- Existing route behavior tests remain passing.
- Test coverage catches probe contract regressions.

## Implementation notes
- Prefer behavior assertions over fragile exact payload snapshots.
- Keep tests deterministic and minimal.

## Completion notes
- Added `app/tests/probe_contract.rs` to cover probe contract behavior in one deterministic integration test.
- Assertions include liveness (`/livez`) and compatibility (`/health`) returning `200` with `ok` while readiness is still `Starting`.
- Assertions include readiness (`/readyz`) returning `503/not_ready` before `ProbeState::mark_ready()` and `200/ok` after transition.
- Kept existing route behavior tests intact; `app/tests/journal_filtering.rs` still passes.
- Ran targeted and full test suites successfully.
