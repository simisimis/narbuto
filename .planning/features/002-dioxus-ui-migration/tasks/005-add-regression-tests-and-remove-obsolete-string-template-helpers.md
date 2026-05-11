---
type: task
feature_id: 002
feature_slug: dioxus-ui-migration
task_id: 005
task_slug: add-regression-tests-and-remove-obsolete-string-template-helpers
status: completed
created: 2026-05-11
updated: 2026-05-11
---

# 005 Task: Add regression tests and remove obsolete string-template helpers

## Objective
Finalize migration with regression coverage and removal of legacy string-template UI code.

## Context links
- `../prd.md`
- `../tasks.md`

## Scope
- In:
  - Update/add tests for route + content behavior after Dioxus migration
  - Remove obsolete helper functions and dead rendering paths
  - Confirm build/test pass in final state
- Out:
  - New product features

## Step checklist
- [x] Update existing tests to validate migrated rendering behavior.
- [x] Add focused tests for theme script presence and key page content markers.
- [x] Remove obsolete string-template helpers from `ui` module.
- [x] Run validation checks (`cargo test`, targeted run checks).

## Acceptance criteria
- Test suite passes with migrated Dioxus rendering.
- No primary page rendering path relies on manual full-page string templates.
- Routes and response semantics remain stable.

## Implementation notes
- Prefer behavior assertions over brittle large HTML snapshots.
- Keep deletions conservative and reviewable.

## Completion notes
- Replaced remaining journal list/detail HTML fragment assembly with Dioxus `rsx!` blocks in `app/src/ui/pages.rs`.
- Replaced string-returning UI helpers with reusable Dioxus components (`FilterLinks`, `StatusBadge`) in `app/src/ui/components.rs`.
- Added regression assertions in `app/tests/journal_filtering.rs` for landing page marker + theme script presence.
- Validation: `cargo check` and full `cargo test` pass.
