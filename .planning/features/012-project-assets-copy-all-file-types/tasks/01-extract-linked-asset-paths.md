---
type: task
feature_id: 012
feature_slug: project-assets-copy-all-file-types
task_id: 01
task_slug: extract-linked-asset-paths
status: completed
created: 2026-05-20
updated: 2026-05-20
---

# Task 01: Implement link-driven asset fetch for local `./assets/...` references

## Objective
Replace image-only behavior by handling local linked assets (from markdown parsing) regardless of extension.

## Context links
- PRD: `../prd.md`
- Tasks overview: `../tasks.md`

## Scope
### In scope
- Locate markdown asset handling flow.
- Handle both image and normal markdown links.
- Keep only local `./assets/...` references.
- Resolve safe project-relative paths.
- Cache linked assets under slug-scoped static path.

### Out of scope
- Full regression suite updates (Task 03).

## Steps
- [x] Locate parser code that processes markdown asset links.
- [x] Generalize handling from image-only to any linked file extension.
- [x] Keep path normalization/traversal safety.
- [x] Keep destination scoped to `static/journal-assets/<slug>/assets/`.
- [x] Run minimal check for touched module.

## Acceptance criteria
- Local linked non-image assets are fetched and cached.
- Existing linked image behavior remains working.
- Writes remain contained to `static/journal-assets/<slug>/assets/`.

## Implementation notes
- Keep behavior deterministic.
- Reuse existing asset download and path helpers.

## Completion notes
- Changed: `app/src/content/github.rs`
- Implemented link-driven asset download/caching path used during markdown processing.
- Verification: `cd app && cargo test content::github::tests::` (pass).
