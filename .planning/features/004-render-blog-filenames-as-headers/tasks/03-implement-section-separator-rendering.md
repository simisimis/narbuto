---
type: task
feature_id: 004
feature_slug: render-blog-filenames-as-headers
task_id: 03
task_slug: implement-section-separator-rendering
status: completed
created: 2026-05-12
updated: 2026-05-12
---

# Task 03: Implement section separator rendering

## Objective
Add a visible separator line between consecutive rendered file sections in merged HTML output.

## Context links
- PRD: `../prd.md`
- Task overview: `../tasks.md`

## Scope
### In scope
- Add separator between each adjacent section.
- Ensure no separator before first section.
- Ensure no separator after last section.

### Out of scope
- Theme-specific custom separator styling API.
- Non-HTML output targets.

## Step checklist
- [x] Identify section concatenation logic in renderer.
- [x] Insert separator element between section joins.
- [x] Verify boundary conditions (first/last section).

## Acceptance criteria
- Exactly one separator appears at each internal boundary.
- Zero separators appear before first and after last section.
- Output remains valid static HTML.

## Implementation notes
- Use `<hr>` (or existing equivalent divider element in renderer stack).
- Keep output deterministic regardless of number of files.

## Completion notes
- Added `append_section_markdown` in `content/github.rs` and switched section merge to use it.
- Separator is now a literal `<hr>` inserted only between adjacent sections.
- Added unit test `adds_hr_between_sections_only` to verify count and boundary behavior.
