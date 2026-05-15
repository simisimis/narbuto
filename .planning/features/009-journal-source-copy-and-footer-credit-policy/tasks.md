---
type: task-overview
feature_id: 009
feature_slug: journal-source-copy-and-footer-credit-policy
status: completed
change_type: feature
version_bump: minor
version_targets:
  - app/Cargo.toml
  - app/package.json
created: 2026-05-15
updated: 2026-05-15
---

# Task Overview: Journal Source Copy Update and Footer Credit Policy

## Release metadata
- Change type: feature
- Required version bump: minor
- Likely version targets:
  - app/Cargo.toml
  - app/package.json

## Tasks
| ID | Status | Title | Path |
|---|---|---|---|
| 01 | completed | Replace journal section copy and add source repo link | `tasks/01-replace-journal-copy-and-add-source-link.md` |
| 02 | completed | Implement footer ownership text and credit policy | `tasks/02-implement-footer-ownership-and-credit-policy.md` |
| 03 | completed | Update tests for copy, source link, and footer text | `tasks/03-update-tests-for-copy-link-and-footer.md` |

## Current active task
- none (all planned tasks completed)

## Context loading rules
- Always load and follow:
  - `../prd.md`
  - `../tasks.md`
  - current task file
- Keep work scoped to this feature folder and directly affected app files.

## Completion behavior
- When the last planned task is completed, `work-task` should:
  - set this `tasks.md` status to `completed`
  - set `../prd.md` status to `completed`
  - perform the required version bump (`minor`) in likely targets:
    - `app/Cargo.toml`
    - `app/package.json`
