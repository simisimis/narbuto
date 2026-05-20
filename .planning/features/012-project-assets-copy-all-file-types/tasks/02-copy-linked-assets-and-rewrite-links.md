---
type: task
feature_id: 012
feature_slug: project-assets-copy-all-file-types
task_id: 02
task_slug: copy-linked-assets-and-rewrite-links
status: completed
created: 2026-05-20
updated: 2026-05-20
---

# Task 02: Rewrite image + non-image links and warn/continue on missing linked assets

## Objective
Rewrite local `./assets/...` links (image and non-image) to static paths after successful caching, and warn/continue when linked asset fetch fails.

## Context links
- PRD: `../prd.md`
- Tasks overview: `../tasks.md`

## Scope
### In scope
- Rewrite both `![]()` and `[]()` local asset links.
- Keep rewrite target under `/static/journal-assets/<slug>/assets/...`.
- Leave external/absolute and non-`assets` local links unchanged.
- Warn and continue on missing/broken linked assets.

### Out of scope
- Full regression suite expansion (Task 03).

## Steps
- [x] Locate markdown link rewrite logic.
- [x] Extend rewrite matching to image + non-image links.
- [x] Keep rewrite destination format aligned with asset cache location.
- [x] Add warning-and-continue behavior for failed linked downloads.
- [x] Run minimal verification on module tests.

## Acceptance criteria
- Non-image local asset links are rewritten to static paths.
- Existing image rewrite behavior remains correct.
- Missing linked files produce warning and do not fail parse.
- External/absolute and non-`assets` local links remain unchanged.

## Implementation notes
- Reuse existing path builder for consistency.

## Completion notes
- Changed: `app/src/content/github.rs`
- Rewriter now matches markdown image and standard links.
- Missing linked asset download now warns and keeps original link unchanged.
- Verification: `cd app && cargo test content::github::tests::` (pass).
