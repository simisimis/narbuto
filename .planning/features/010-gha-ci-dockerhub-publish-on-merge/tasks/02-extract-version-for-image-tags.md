---
type: task
task_id: 02
feature_id: 010
feature_slug: gha-ci-dockerhub-publish-on-merge
status: completed
created: 2026-05-15
updated: 2026-05-15
---

# Task 02: Extract app version from Cargo.toml for image tagging

## Objective
Read the app version from `app/Cargo.toml` and expose it in workflow outputs/env for later Docker image tags.

## Context links
- `../prd.md`
- `../tasks.md`

## Scope
### In scope
- Add deterministic version parsing from `app/Cargo.toml`.
- Make parsed version available to downstream job/steps.

### Out of scope
- Docker login/build/push.

## Step checklist
- [x] Add workflow step to parse `version` from `app/Cargo.toml`.
- [x] Validate version value is non-empty.
- [x] Expose value using step/job outputs.
- [x] Use clear variable naming (`APP_VERSION`).

## Acceptance criteria
- Workflow can produce a version value from `app/Cargo.toml`.
- Downstream job can reference the parsed version.

## Implementation notes
- Prefer simple shell parsing with clear failure behavior.
- Fail fast if parsing fails.

## Completion notes
- Added `Read app version from Cargo.toml` step in `.github/workflows/ci.yml`.
- Implemented deterministic parse with `awk` from `app/Cargo.toml` and explicit failure if version is empty.
- Exposed parsed version as `APP_VERSION` (`GITHUB_ENV`) and `app_version` step output (`GITHUB_OUTPUT`).
- Exposed job output `jobs.ci.outputs.app_version` for downstream jobs via `needs.ci.outputs.app_version`.
