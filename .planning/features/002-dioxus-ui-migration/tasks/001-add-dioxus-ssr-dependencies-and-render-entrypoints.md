---
type: task
feature_id: 002
feature_slug: dioxus-ui-migration
task_id: 001
task_slug: add-dioxus-ssr-dependencies-and-render-entrypoints
status: completed
created: 2026-05-11
updated: 2026-05-11
---

# 001 Task: Add Dioxus SSR dependencies and render entrypoints

## Objective
Introduce Dioxus SSR dependencies and a minimal rendering entrypoint that can be called from existing Axum handlers.

## Context links
- `../prd.md`
- `../tasks.md`

## Scope
- In:
  - Add required Dioxus crates in `app/Cargo.toml`
  - Add base SSR render function(s) in `app/src/ui/`
  - Keep existing routes and behavior unchanged at this step
- Out:
  - Full page migration
  - Handler behavior changes

## Step checklist
- [x] Add Dioxus SSR dependencies.
- [x] Create a minimal UI render shell (document/head/body/container) using Dioxus.
- [x] Expose stable render function signatures for landing/journal/detail pages.
- [x] Confirm app compiles with new dependencies.

## Acceptance criteria
- Build passes with Dioxus dependencies enabled.
- `ui` module exports render entrypoints used by handlers.
- No route contract changes.

## Implementation notes
- Keep this task thin and low-risk.
- Preserve current CSS embedding approach until later tasks.

## Completion notes
- Added `dioxus` + `dioxus-ssr` runtime dependencies in `app/Cargo.toml`.
- Switched shared page shell rendering in `app/src/ui/mod.rs` to Dioxus SSR while preserving existing render entrypoint signatures used by handlers.
- Verified with `cargo check` and targeted UI test.
