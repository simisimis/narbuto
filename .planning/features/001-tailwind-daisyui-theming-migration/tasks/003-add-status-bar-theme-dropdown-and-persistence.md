---
type: task
feature_id: 001
feature_slug: tailwind-daisyui-theming-migration
task_id: 003
task_slug: add-status-bar-theme-dropdown-and-persistence
status: completed
created: 2026-05-11
updated: 2026-05-11
---

# Task 003: Add status bar theme dropdown and persistence

## Objective
Add a theme dropdown in the status bar that applies selected theme immediately and persists user choice.

## Context links
- PRD: `../prd.md`
- Tasks overview: `../tasks.md`

## Scope
### In scope
- Add status bar dropdown UI listing available themes.
- Apply selected theme instantly without page reload.
- Persist selected theme (e.g., localStorage) and restore on app load.

### Out of scope
- Full page/component migration.
- Legacy styling removal.

## Step checklist
- [x] Add theme dropdown control to status bar.
- [x] Bind options to theme list from Task 002.
- [x] Apply theme on change event.
- [x] Persist selected theme.
- [x] Restore persisted theme during app initialization.
- [x] Validate no-reload behavior.

## Acceptance criteria
- Theme dropdown is visible in status bar.
- Theme applies immediately when changed.
- Theme selection persists after refresh/restart (within client storage scope).

## Implementation notes
- Provide safe fallback to default theme when saved value is invalid/missing.
- Keep dropdown implementation simple and accessible.

## Completion notes
- Replaced cycling theme button with a status-bar dropdown (`<select id="theme-select">`).
- Dropdown options are populated from `NARBUTO_THEMES` (comma-separated), always including `light` and `dark` by default.
- On selection change, theme applies immediately via `data-theme` without page reload.
- Selected value is persisted in `localStorage` and restored on page load.
- Verified with:
  - `cd app && cargo check`
  - `cd app && cargo test -q`
