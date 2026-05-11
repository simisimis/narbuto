---
type: task
feature_id: 002
feature_slug: dioxus-ui-migration
task_id: 004
task_slug: migrate-journal-detail-not-found-and-preserve-handler-behavior
status: completed
created: 2026-05-11
updated: 2026-05-11
---

# 004 Task: Migrate journal detail/not-found and preserve handler behavior

## Objective
Migrate journal detail and not-found page rendering to Dioxus while keeping HTTP status code behavior unchanged.

## Context links
- `../prd.md`
- `../tasks.md`

## Scope
- In:
  - Journal detail page render migration
  - Not-found page render migration
  - Preserve 200/404 behavior in handlers
- Out:
  - Routing changes
  - Content ingestion logic changes

## Step checklist
- [x] Implement Dioxus journal detail component for existing post data.
- [x] Implement Dioxus not-found component for missing slug.
- [x] Wire handler rendering calls without changing response codes.
- [x] Verify markdown body rendering remains safe and intact.

## Acceptance criteria
- `/journal/{slug}` returns 200 for found posts and 404 for missing slugs.
- Rendered page structure and information are equivalent to current behavior.
- No regressions in non-UI web module behavior.

## Implementation notes
- Keep web handler logic thin; prefer moving display concerns into `ui`.

## Completion notes
- Migrated `render_journal_post_page` in `app/src/ui/pages.rs` to Dioxus SSR for both found and not-found states.
- Preserved existing handler API and 200/404 behavior by keeping `web` module wiring unchanged.
- Kept markdown content rendering intact via `dangerous_inner_html` for post body HTML.
- Verified behavior with route integration test.
