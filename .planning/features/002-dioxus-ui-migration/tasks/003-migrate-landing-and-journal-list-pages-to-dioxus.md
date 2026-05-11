---
type: task
feature_id: 002
feature_slug: dioxus-ui-migration
task_id: 003
task_slug: migrate-landing-and-journal-list-pages-to-dioxus
status: completed
created: 2026-05-11
updated: 2026-05-11
---

# 003 Task: Migrate landing and journal list pages to Dioxus

## Objective
Replace landing and journal list page string rendering with Dioxus components while preserving current UX behavior.

## Context links
- `../prd.md`
- `../tasks.md`

## Scope
- In:
  - Landing page render migration
  - Journal list page migration (including empty state and filter state)
  - Preserve tag filter output and links
- Out:
  - Journal detail page migration
  - Route-level behavior changes

## Step checklist
- [x] Implement Dioxus landing page component and wire render output.
- [x] Implement Dioxus journal list component.
- [x] Preserve filtering states: no posts, filtered-empty, filtered-results.
- [x] Preserve status badges and tag rendering behavior.

## Acceptance criteria
- Landing and journal list pages render through Dioxus.
- Existing filter UX still works (`/journal?tag=...`).
- Generated pages still include current style/theme wrapper behavior.

## Implementation notes
- Keep test assertions focused on behavior/content, not fragile full-page snapshots.

## Completion notes
- Migrated landing page body rendering in `app/src/ui/pages.rs` to Dioxus SSR elements.
- Migrated journal list page rendering (hero, filter state message, filter links block, post entries block) to Dioxus SSR.
- Preserved all journal list states: warmup empty (`all_posts` empty), filtered empty, and filtered results.
- Preserved status badge and filter link behavior via shared helpers in `ui/components.rs`.
