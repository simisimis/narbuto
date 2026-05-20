---
type: task-overview
feature_id: 012
feature_slug: project-assets-copy-all-file-types
status: completed
change_type: bugfix
version_bump: patch
version_targets:
  - app/Cargo.toml
created: 2026-05-20
updated: 2026-05-20
---

# Tasks Overview: Copy Linked Project Asset Files for All File Types

## Task List

| ID | Status    | Title | File |
|---|---|---|---|
| 01 | completed | Implement link-driven asset fetch for local `./assets/...` references | `tasks/01-extract-linked-asset-paths.md` |
| 02 | completed | Rewrite image + non-image links and warn/continue on missing linked assets | `tasks/02-copy-linked-assets-and-rewrite-links.md` |
| 03 | completed | Add regression tests for link-driven asset handling | `tasks/03-add-regression-tests.md` |

## Current active task
- none (completed)

## Context loading rules
- Always load these files first when working a task:
  - `./prd.md`
  - `./tasks.md`
  - active task file under `./tasks/`
- Keep work scoped to this feature only.
- Do not change unrelated features or global behavior outside this parser scope.

## Release / Versioning notes
- Change type: `bugfix`
- Required version bump: `patch`
- Likely version targets:
  - `app/Cargo.toml`
- When the last planned task is completed, `work-task` should:
  - mark this `tasks.md` as completed,
  - mark `prd.md` as completed,
  - apply the required version bump in listed targets.
