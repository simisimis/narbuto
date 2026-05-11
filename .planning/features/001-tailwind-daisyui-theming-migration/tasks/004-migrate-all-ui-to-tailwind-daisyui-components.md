---
type: task
feature_id: 001
feature_slug: tailwind-daisyui-theming-migration
task_id: 004
task_slug: migrate-all-ui-to-tailwind-daisyui-components
status: pending
created: 2026-05-11
updated: 2026-05-11
---

# Task 004: Migrate all app UI to Tailwind/daisyUI components

## Objective
Move all user-facing pages, layouts, and shared components to Tailwind/daisyUI patterns.

## Context links
- PRD: `../prd.md`
- Tasks overview: `../tasks.md`

## Scope
### In scope
- Migrate all routes/pages.
- Migrate shared UI pieces (navigation, forms, tables, modals, alerts, cards, buttons).
- Ensure styling consistency with daisyUI defaults.

### Out of scope
- Legacy dependency cleanup in package/config manifests (handled in Task 005).

## Step checklist
- [ ] Inventory all user-facing screens/components.
- [ ] Migrate layout and navigation shell.
- [ ] Migrate forms and controls.
- [ ] Migrate data display components.
- [ ] Migrate feedback/overlay components.
- [ ] Run manual pass through major user flows.

## Acceptance criteria
- 100% of user-facing UI uses Tailwind/daisyUI classes/components.
- No blocking visual/functionality issues in major app flows.
- UI remains consistent across screens.

## Implementation notes
- Do migration in small batches by area.
- Prefer daisyUI component conventions over custom CSS.

## Completion notes
- Pending.
