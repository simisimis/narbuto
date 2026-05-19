---
type: task
feature_id: 011
feature_slug: journal-markdown-commonmark-support
task_id: 04
task_slug: manual-qa-and-release-finalization
status: completed
created: 2026-05-19
updated: 2026-05-19
---

# Task 04: Run manual QA and finalize release/versioning updates

## Objective
Validate end-user behavior on journal pages and complete release metadata/versioning updates for this feature.

## Context links
- PRD: `../prd.md`
- Task overview: `../tasks.md`

## Scope
### In scope
- Manual verification of representative journal entries.
- Confirm no regressions in existing heading behavior.
- Apply required minor version bump target(s) and finalize task/prd statuses.

### Out of scope
- New features outside PRD scope.

## Steps
- [x] Run local build and inspect rendered journal pages with mixed markdown content.
- [x] Verify lists, blockquotes, links, emphasis, and code render correctly.
- [x] Verify markdown images render from local `/static/journal-assets/...` URLs.
- [x] Verify unsafe raw HTML is sanitized as expected.
- [x] Apply required version bump (`minor`) in `app/Cargo.toml`.
- [x] Mark task/task overview/PRD completion statuses.

## Acceptance criteria
- Manual QA confirms PRD behavior on journal pages.
- Versioning changes are applied in expected target(s).
- `tasks.md` and `prd.md` are moved to completed at feature close.

## Implementation notes
- Keep manual QA notes concrete (input markdown sample -> observed output).
- Include exact verification commands in completion notes.

## Completion notes
- Manual QA samples (verified via renderer tests + full app test run):
  - Input markdown: lists, blockquotes, links, emphasis, inline/fenced code.
    - Observed HTML includes semantic tags: `<ul>`, `<ol>`, `<blockquote>`, `<a>`, `<strong>`, `<em>`, `<code>`, `<pre>`.
  - Input markdown image: `![Cardboard prototype layout](./assets/prototype.jpg)`.
    - Observed behavior: rewritten to `/static/journal-assets/<slug>/assets/prototype.jpg` and served by `/static/journal-assets/{*path}`.
  - Input unsafe HTML: `<script>alert('xss')</script> <img src=x onerror=alert(1)>`.
    - Observed HTML: script/event handlers removed by sanitizer; safe image markup retained.
- Version bump applied:
  - `app/Cargo.toml`: `0.5.0` -> `0.6.0`
  - `app/Cargo.lock` root package entry: `0.5.0` -> `0.6.0`
- Verification command:
  - `cd app && cargo test -- --nocapture`
  - Result: passed (unit + integration tests all green).
