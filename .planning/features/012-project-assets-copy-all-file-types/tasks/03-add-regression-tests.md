---
type: task
feature_id: 012
feature_slug: project-assets-copy-all-file-types
task_id: 03
task_slug: add-regression-tests
status: completed
created: 2026-05-20
updated: 2026-05-20
---

# Task 03: Add regression tests for link-driven asset handling

## Objective
Add regression coverage for link-driven asset rewrite behavior for non-image files and missing linked asset handling.

## Context links
- PRD: `../prd.md`
- Tasks overview: `../tasks.md`

## Scope
### In scope
- Add/extend tests for markdown image + standard link rewrite behavior.
- Add tests that non-`assets` local links and external links are not rewritten.
- Add tests for path safety guard behavior.
- Run targeted tests and one broader sanity check.

### Out of scope
- End-to-end network integration tests against live GitHub API.
- Rework of unrelated test infrastructure.

## Steps
- [x] Add unit tests for mixed markdown links (image + non-image).
- [x] Add unit tests that non-`assets` and external links stay unchanged.
- [x] Add/keep path traversal rejection tests.
- [x] Run targeted tests and one broader sanity check.

## Acceptance criteria
- Tests validate non-image link rewrite behavior.
- Tests validate non-target links are not rewritten.
- Tests validate safety checks still reject escaping paths.

## Implementation notes
- Keep tests deterministic and fast.
- Focus on parser/link-handling units already present in `content/github.rs`.

## Completion notes
- Changed: `app/src/content/github.rs`
- Added regression tests for non-image rewrite, unchanged external/non-`assets` links, and non-`assets` path rejection.
- Verification: `cd app && cargo test content::github::tests::` (pass, 12 tests).
