---
type: task
feature_id: 005
feature_slug: add-theme-label-to-selector
task_id: 02
task_slug: update-shared-theme-selector-layout-and-labeling
status: completed
created: 2026-05-12
updated: 2026-05-12
---

# Task 02: Update shared theme selector layout and labeling

## Objective
Modify the shared theme selector component so it renders a label to the left of the dropdown and applies everywhere the selector is used.

## Context links
- PRD: `../prd.md`
- Task overview: `../tasks.md`

## Scope
### In scope
- Update the shared theme selector component.
- Render a left-side label in the same row as the dropdown.
- Keep current dropdown behavior and script integration intact.
- Apply the change globally to all current and future placements of the shared selector.

### Out of scope
- Per-page one-off layout patches.
- Changing theme options or persistence logic.
- Broader header or navbar redesign.

## Step checklist
- [x] Locate the shared theme selector component.
- [x] Add label markup to the left of the dropdown.
- [x] Preserve existing select ID, script behavior, and value flow.
- [x] Verify layout remains consistent in existing placements.

## Acceptance criteria
- Theme selector shows a left-side label in all shared usages.
- Theme selector behavior remains unchanged apart from labeling.
- Layout remains on a single horizontal row.

## Implementation notes
- Keep markup simple and reusable.
- Prefer semantic label association if it fits the existing component structure.

## Completion notes
- Updated the shared `ThemeSelector` component in `app/src/ui/components.rs`.
- Added a linked visible label to the left of the select using `for="theme-select"`.
- Preserved the existing select ID, `aria-label`, and theme-selection script integration.
- Kept the change component-scoped so it applies everywhere the shared selector is used.
