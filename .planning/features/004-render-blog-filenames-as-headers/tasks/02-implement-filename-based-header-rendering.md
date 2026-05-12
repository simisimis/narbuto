---
type: task
feature_id: 004
feature_slug: render-blog-filenames-as-headers
task_id: 02
task_slug: implement-filename-based-header-rendering
status: completed
created: 2026-05-12
updated: 2026-05-12
---

# Task 02: Implement filename-based header rendering

## Objective
Render each merged markdown file section with a header derived from its filename.

## Context links
- PRD: `../prd.md`
- Task overview: `../tasks.md`

## Scope
### In scope
- Parse each markdown filename using `{number}-{header}.md`.
- Strip numeric prefix and extension to derive title.
- Insert derived title at the beginning of that file’s rendered section.
- Apply configurable header level (`h1` or `h2`), default `h1`.

### Out of scope
- Handling malformed filenames beyond current pipeline behavior.
- Duplicate title handling.
- Manual per-file title override.

## Step checklist
- [x] Locate merge/render stage where per-file section HTML is created.
- [x] Add filename parsing utility for title extraction.
- [x] Add/plug header-level config with `h1` default.
- [x] Inject generated header into each section before rendered markdown content.

## Acceptance criteria
- Every merged file section starts with a derived title header.
- Title extraction supports multi-digit file prefixes (e.g., `10-foo.md`).
- Header level follows config and falls back to `h1`.

## Implementation notes
- Keep parser logic small and testable.
- Ensure title text is safely escaped/sanitized as needed by current renderer.

## Completion notes
- Implemented section header rendering in `content/github.rs` during project markdown merge.
- Added filename title extraction from `{number}-{header}.md` supporting multi-digit prefixes.
- Added content config `section_header_level` (`h1`/`h2`) with default `h1` and env/file support.
- Added unit tests for title extraction and `h1`/`h2` rendering behavior.
