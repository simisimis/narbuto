---
type: task
feature_id: 011
feature_slug: journal-markdown-commonmark-support
task_id: 03
task_slug: add-markdown-rendering-tests
status: completed
created: 2026-05-19
updated: 2026-05-19
---

# Task 03: Add automated tests for required markdown syntax

## Objective
Add or update automated tests to verify journal markdown rendering for all required syntax and guard against regressions.

## Context links
- PRD: `../prd.md`
- Task overview: `../tasks.md`

## Scope
### In scope
- Add tests for required syntax coverage in journal context.
- Add malformed markdown resilience test(s).
- Update fixtures/snapshots if needed.

### Out of scope
- Visual design/CSS snapshot testing beyond structural correctness.

## Steps
- [x] Add test cases for headings, paragraphs, unordered lists, ordered lists, blockquotes.
- [x] Add test cases for links, emphasis, inline code, fenced code blocks.
- [x] Add malformed markdown input test ensuring no crash and valid HTML output.
- [x] Verify non-journal paths are unaffected (targeted regression check).
- [x] Document commands/results in completion notes.

## Acceptance criteria
- Automated tests cover all PRD-required markdown elements.
- Tests pass locally/CI for updated renderer.
- Regressions are caught by at least one failing test before fix (or clearly documented rationale if not practical).

## Implementation notes
- Use stable assertions on semantic HTML output.
- Prefer focused tests over brittle full-page snapshots unless already established.

## Completion notes
- Added/updated tests:
  - `app/src/content/parse.rs`
    - `renders_commonmark_basics_for_journal_body`
    - `sanitizes_raw_html_from_markdown_body`
  - `app/src/content/github.rs`
    - `rewrites_relative_markdown_images_to_local_public_urls`
    - `resolves_project_relative_asset_path`
    - `rejects_asset_path_escaping_project_directory`
  - `app/src/web/mod.rs`
    - `sanitizes_asset_path_and_blocks_traversal`
- Regression check command:
  - `cd app && cargo test -- --nocapture`
  - result: all tests passed (`31` unit + `2` integration).
- Malformed/safety behavior:
  - sanitizer blocks unsafe script attributes and unsafe URL patterns.
  - parser/sanitizer path remains resilient and non-panicking for tested markdown inputs.
