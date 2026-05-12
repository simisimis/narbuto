---
type: task
feature_id: 004
feature_slug: render-blog-filenames-as-headers
task_id: 04
task_slug: add-tests-for-merged-html-output-behavior
status: completed
created: 2026-05-12
updated: 2026-05-12
---

# Task 04: Add tests for merged HTML output behavior

## Objective
Cover header extraction/rendering and separator behavior with automated tests.

## Context links
- PRD: `../prd.md`
- Task overview: `../tasks.md`

## Scope
### In scope
- Tests for extracting title from `{number}-{header}.md`.
- Tests for default header level (`h1`) and configured `h2`.
- Tests for separator placement between sections only.
- Tests for multi-digit prefixes.

### Out of scope
- End-to-end visual theme testing.
- Duplicate-title scenarios.

## Step checklist
- [x] Add unit tests for filename parser/title extraction.
- [x] Add rendering tests for per-section header insertion.
- [x] Add rendering tests for separator boundary behavior.
- [x] Validate no regression in existing merge output path.

## Acceptance criteria
- Test suite verifies all PRD functional requirements for this feature.
- Tests fail before implementation and pass after implementation.
- Existing related tests remain green.

## Implementation notes
- Use small fixture sets with predictable filenames and markdown content.
- Assert exact HTML fragments for headers and separators where stable.

## Completion notes
- Added unit tests for filename title extraction, header rendering, separator placement, and heading shifting behavior.
- Added coverage for multi-digit prefixes and fenced code blocks to avoid rewriting code examples.
- Validated the full app test suite after content and UI changes.
