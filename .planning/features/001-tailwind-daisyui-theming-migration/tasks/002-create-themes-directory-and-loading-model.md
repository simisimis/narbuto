---
type: task
feature_id: 001
feature_slug: tailwind-daisyui-theming-migration
task_id: 002
task_slug: create-themes-directory-and-loading-model
status: pending
created: 2026-05-11
updated: 2026-05-11
---

# Task 002: Create `themes/` directory and theme loading model

## Objective
Introduce a `themes/` directory with `<theme-name>.css` files and establish how themes are discovered and applied.

## Context links
- PRD: `../prd.md`
- Tasks overview: `../tasks.md`

## Scope
### In scope
- Create `themes/` directory in the appropriate app location.
- Add initial theme files in `<theme-name>.css` format.
- Define/load a list of available themes for UI consumption.
- Implement theme application hook/mechanism used by runtime selector.

### Out of scope
- Final status bar dropdown behavior.
- Full app UI migration.

## Step checklist
- [ ] Create `themes/` directory.
- [ ] Add initial theme CSS files.
- [ ] Add theme metadata/list mapping (name, value, file).
- [ ] Implement theme apply method (without selector UI yet).
- [ ] Verify switching via manual trigger/dev test.

## Acceptance criteria
- `themes/` directory exists with valid `<theme-name>.css` files.
- Theme loading model is implemented and reusable.
- Theme can be applied programmatically at runtime.

## Implementation notes
- Keep theme naming predictable and lowercase (e.g., `light.css`, `dark.css`).
- Ensure file loading approach is compatible with current bundler/framework.

## Completion notes
- Pending.
