---
type: task
feature_id: 011
feature_slug: journal-markdown-commonmark-support
task_id: 02
task_slug: implement-journal-commonmark-rendering
status: completed
created: 2026-05-19
updated: 2026-05-19
---

# Task 02: Implement CommonMark rendering for journal pages only

## Objective
Implement markdown rendering updates so journal pages support required CommonMark basics while keeping changes scoped to journal content only.

## Context links
- PRD: `../prd.md`
- Task overview: `../tasks.md`

## Scope
### In scope
- Update journal markdown conversion code.
- Preserve existing heading rendering.
- Add sanitization step per Task 01 plan.

### Out of scope
- Non-journal markdown rendering (blog/other areas).
- GFM extras (tables, task lists, strikethrough).

## Steps
- [x] Apply parser integration/configuration from Task 01.
- [x] Ensure required syntax renders (lists, blockquotes, links, emphasis, code).
- [x] Ensure malformed markdown does not crash rendering.
- [x] Keep logic limited to journal rendering path.
- [x] Update completion notes with changed files and rationale.

## Acceptance criteria
- Journal markdown renders required CommonMark basics into semantic HTML.
- Rendering changes do not alter non-journal markdown paths.
- No runtime crash on malformed markdown samples.

## Implementation notes
- Keep implementation deterministic and easy to read for junior developers.
- Prefer minimal, reviewable code changes.

## Completion notes
- Implemented journal markdown pipeline updates in `app/src/content/parse.rs`:
  - parser options are now explicit CommonMark-basics focused (`Options::empty()`), removing GFM extras from this path.
  - added HTML sanitization (`ammonia`) after markdown rendering and before UI injection.
  - sanitizer allowlist keeps semantic journal tags (`h*`, `p`, `ul/ol/li`, `blockquote`, `a`, `code/pre`, `em/strong`, `hr`) and safe link protocols.
- Added coverage in `app/src/content/parse.rs` tests for:
  - CommonMark basics rendering (lists, quote, links, emphasis, inline/fenced code).
  - raw HTML sanitization (script/img/event-attr stripping).
- Updated `app/src/ui/journal-content.css` so rendered list and quote markup is visibly styled (bullets/numbers/blockquote/code).
- Added journal image support:
  - markdown image references with relative paths are rewritten to local static URLs.
  - referenced assets are downloaded and cached under `app/static/journal-assets/...` during content sync.
  - web route `/static/journal-assets/{*path}` now serves cached journal assets.
- Scope control: changes are limited to journal content path (`content::parse` output consumed by journal page render).
