---
type: task
task_id: 01
feature_id: 010
feature_slug: gha-ci-dockerhub-publish-on-merge
status: completed
created: 2026-05-15
updated: 2026-05-15
---

# Task 01: Create CI workflow trigger and Rust build/test job

## Objective
Create a GitHub Actions workflow that runs on `push` to `main` and executes `cargo build` and `cargo test`.

## Context links
- `../prd.md`
- `../tasks.md`

## Scope
### In scope
- Add workflow file under `.github/workflows/`.
- Configure trigger for merge result (`push` to `main`).
- Add CI job with checkout, Rust setup, build, and test.

### Out of scope
- Docker build/push steps.
- Version extraction logic.

## Step checklist
- [x] Create workflow YAML with `on: push` for `main`.
- [x] Add explicit minimal permissions.
- [x] Add `ci` job on Ubuntu runner.
- [x] Add steps: checkout, Rust toolchain setup, `cargo build`, `cargo test`.
- [x] Confirm YAML is valid.

## Acceptance criteria
- Workflow exists in `.github/workflows/`.
- Workflow starts on pushes to `main`.
- `cargo build` and `cargo test` run in CI job.

## Implementation notes
- Prefer official actions (`actions/checkout`, `dtolnay/rust-toolchain` or equivalent).
- Keep step names clear for junior developers.

## Completion notes
- Added `.github/workflows/ci.yml` with `push` trigger for `main` and minimal `contents: read` permission.
- Implemented CI steps using Nix: install Nix, warm cache, build flake output via `nix build .#narbuto`, then run `cargo build` and `cargo test` inside `nix develop`.
- Kept Docker publish/version extraction out of scope for follow-up tasks.
