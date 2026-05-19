---
type: task
feature_id: 011
feature_slug: journal-markdown-commonmark-support
task_id: 01
task_slug: map-journal-rendering-and-parser-plan
status: completed
created: 2026-05-19
updated: 2026-05-19
---

# Task 01: Map current journal markdown pipeline and define parser plan

## Objective
Identify where journal markdown is converted to HTML today and define the exact parser/sanitization approach needed to support CommonMark basics for journal pages.

## Context links
- PRD: `../prd.md`
- Task overview: `../tasks.md`

## Scope
### In scope
- Locate journal markdown render entrypoint(s).
- Document current behavior gaps vs PRD requirements.
- Choose parser configuration and sanitization strategy.

### Out of scope
- Implementing rendering changes.
- Adding/updating tests.

## Steps
- [x] Locate code path responsible for journal markdown-to-HTML conversion.
- [x] List current supported markdown elements and missing required elements.
- [x] Define parser options for required CommonMark basics.
- [x] Define sanitization behavior for raw HTML content.
- [x] Record implementation plan in task completion notes.

## Acceptance criteria
- Clear file-level map of current journal rendering pipeline exists.
- Parser/sanitizer plan is explicit enough for direct implementation in Task 02.
- Scope boundary (journal-only) is preserved in the plan.

## Implementation notes
- Prefer existing maintained markdown libraries already in the project stack.
- Avoid regex-only parsing approaches.

## Completion notes
- Pipeline map (journal-only path):
  - `app/src/content/refresh.rs` -> `fetch_posts_once()`
  - `app/src/content/github.rs` -> `fetch_project_documents()` merges `.md` files per project and injects section headers via `render_section_markdown()`
  - `app/src/content/parse.rs` -> `build_posts_from_documents()` -> `markdown_to_html()`
  - `app/src/web/mod.rs` -> `journal_post_handler()`
  - `app/src/ui/pages.rs` -> `render_journal_post_page()` renders `post.body_html` via `dangerous_inner_html`
- Current behavior vs PRD:
  - Markdown parser already used: `pulldown-cmark` (`app/src/content/parse.rs`).
  - Enabled options currently include tables/strikethrough/task lists/heading attrs; CommonMark basics are expected to parse.
  - No HTML sanitization step exists before `dangerous_inner_html` (PRD gap).
  - `app/src/ui/journal-content.css` styles only headings + `hr`; list/blockquote styling is missing, which can make rendered markdown look "unprocessed".
- Parser plan for Task 02:
  - Keep `pulldown-cmark` as the single parser for journal markdown.
  - Use a journal-focused parser config with required CommonMark basics (headings, paragraphs, lists, blockquotes, links, emphasis, inline/fenced code).
  - Keep behavior scoped to journal rendering path only (`content::parse` -> journal UI).
- Sanitization plan for Task 02:
  - Add explicit HTML sanitization after markdown-to-HTML conversion and before UI rendering.
  - Recommended crate: `ammonia` with a conservative allowlist for semantic content tags (`p`, `h1..h6`, `ul`, `ol`, `li`, `blockquote`, `a`, `code`, `pre`, `hr`, `em`, `strong`).
  - Remove/neutralize scripts/event handlers/unsafe raw HTML.
- Execution plan for next tasks:
  1. Task 02: implement parser+sanitizer path and keep journal-only scope.
  2. Task 03: add tests for all required markdown constructs + malformed markdown resilience.
  3. Task 04: manual QA of real journal entries; confirm sanitized output and no heading regressions.
