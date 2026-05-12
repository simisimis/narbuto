---
type: task
feature_id: 005
feature_slug: add-theme-label-to-selector
task_id: 04
task_slug: add-regression-tests-for-theme-selector-labeling
status: completed
created: 2026-05-12
updated: 2026-05-12
---

# Task 04: Add regression tests for theme selector labeling

## Objective
Add test coverage for shared theme selector markup, accessibility, and header navigation state expectations.

## Context links
- PRD: `../prd.md`
- Task overview: `../tasks.md`

## Scope
### In scope
- Tests for theme selector icon/markup presence in shared output.
- Tests for accessible naming of the select control.
- Tests for active header navigation state where stable.
- Validation that theme selector behavior and persistence hooks remain intact.

### Out of scope
- Browser-level visual screenshot testing.
- End-to-end theme switching UX testing outside the current app test scope.

## Step checklist
- [x] Add tests for label/icon markup in shared selector output.
- [x] Add tests for accessible labeling of the select control.
- [x] Add regression coverage for unchanged script/select integration.
- [x] Run the relevant test suite and confirm no regressions.

## Acceptance criteria
- Tests cover label presence, accessibility, and unchanged selector wiring.
- Relevant tests pass locally.
- Existing theme selector behavior remains stable.

## Implementation notes
- Prefer focused unit or SSR output tests.
- Assert stable HTML fragments rather than fragile full-page snapshots where possible.

## Completion notes
- Added SSR regression tests for active header navigation state on landing and journal pages.
- Added regression coverage for palette emoji selector markup and persistent `aria-label` / `theme-select` wiring.
- Validated the full app test suite after reusable header-link and active-state changes.
