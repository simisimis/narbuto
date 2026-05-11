---
type: task
feature_id: 002
feature_slug: dioxus-ui-migration
task_id: 002
task_slug: refactor-ui-into-component-oriented-modules
status: completed
created: 2026-05-11
updated: 2026-05-11
---

# 002 Task: Refactor `ui/` into component-oriented modules

## Objective
Restructure the UI layer into reusable Dioxus components and page modules to replace monolithic string-template logic.

## Context links
- `../prd.md`
- `../tasks.md`

## Scope
- In:
  - Split `ui` into page + shared component modules
  - Add shared components for layout/header/theme selector/badges
  - Keep existing visual hierarchy and behavior
- Out:
  - New features or redesign

## Step checklist
- [x] Create module structure for pages and shared components.
- [x] Implement shared layout wrapper used by all pages.
- [x] Implement reusable components for filter links and status badges.
- [x] Keep helper boundaries clear between UI and domain data.

## Acceptance criteria
- `app/src/ui/` has clear component/page module separation.
- Shared UI elements are no longer duplicated across pages.
- Module compiles and is ready for page-by-page migration.

## Implementation notes
- Keep component APIs simple and explicit.
- Avoid introducing framework-specific complexity beyond current need.

## Completion notes
- Split UI layer into modules: `ui/pages.rs`, `ui/components.rs`, and `ui/theme.rs` with a slim `ui/mod.rs` export surface.
- Moved shared app layout/header/theme selector into reusable Dioxus components (`render_document`, `Header`, `ThemeSelector`).
- Centralized reusable status badge and filter link rendering in `ui/components.rs` and reused from page renderers.
- Preserved existing render entrypoint signatures and route behavior while reducing monolithic `ui/mod.rs` logic.
