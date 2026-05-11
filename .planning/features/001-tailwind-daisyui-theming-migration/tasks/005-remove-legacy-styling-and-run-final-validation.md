---
type: task
feature_id: 001
feature_slug: tailwind-daisyui-theming-migration
task_id: 005
task_slug: remove-legacy-styling-and-run-final-validation
status: pending
created: 2026-05-11
updated: 2026-05-11
---

# Task 005: Remove legacy styling stack and run final validation

## Objective
Delete old styling system usage/dependencies and verify the app is clean, buildable, and releasable.

## Context links
- PRD: `../prd.md`
- Tasks overview: `../tasks.md`

## Scope
### In scope
- Remove legacy style files/imports/providers/utilities.
- Remove obsolete styling dependencies/config.
- Validate build/test/lint and smoke-test key flows.
- Confirm theme dropdown + persistence behavior still works.

### Out of scope
- New feature additions unrelated to theming migration.

## Step checklist
- [ ] Remove dead style files and stale imports.
- [ ] Remove old styling packages/config.
- [ ] Search for leftover legacy styling references.
- [ ] Run build/test/lint checks.
- [ ] Perform final manual QA pass including theme switching.
- [ ] Update task/docs statuses to completed.

## Acceptance criteria
- No runtime usage of old styling stack remains.
- No obsolete styling dependencies remain.
- Build/test/lint pass.
- Theme switching and persistence work in final state.

## Implementation notes
- Favor explicit search-based cleanup to avoid hidden leftovers.
- Record any intentional temporary exceptions in completion notes.

## Completion notes
- Pending.
