---
type: task
feature_id: 004
feature_slug: render-blog-filenames-as-headers
task_id: 01
task_slug: define-rendering-rules-and-defaults
status: completed
created: 2026-05-12
updated: 2026-05-12
---

# Task 01: Define rendering rules and defaults

## Objective
Finalize concrete behavior for title extraction, header level selection, and separator output so implementation is unambiguous.

## Context links
- PRD: `../prd.md`
- Task overview: `../tasks.md`

## Scope
### In scope
- Confirm filename pattern handling: `{number}-{header}.md` including multi-digit numbers.
- Confirm extracted title format from filename (drop number prefix and `.md`).
- Confirm default header level behavior (`h1`) and allowed override (`h1`/`h2`).
- Confirm separator behavior between sections only.

### Out of scope
- Duplicate-title detection.
- Non-markdown input support.
- Advanced title formatting (e.g., title-case conversion).

## Step checklist
- [x] Document explicit parsing rule for filename to section title.
- [x] Document final separator element choice for output HTML.
- [x] Document where header-level configuration is read from.
- [x] Capture edge-case expectations (first/last section separator rules).

## Acceptance criteria
- Implementation-ready behavior is fully specified with no ambiguity.
- Rules align with PRD functional requirements 1–10.
- Defaults and constraints are clear for a junior developer to implement directly.

## Implementation notes
- Parsing rule: accept files matching `^\d+-(.+)\.md$`.
- Title extraction rule: for a matching filename, section title is capture group 1 (drop numeric prefix and `.md`).
- Header rendering rule: insert one header tag before each file section using level from renderer config `header_level` (`h1` or `h2`), default `h1`.
- Separator rule: insert literal `<hr>` between adjacent rendered file sections.
- Boundary rule: never render `<hr>` before first section or after last section.
- Text transformation rule: keep extracted title text as-is (no title-case conversion, no hyphen replacement).

## Completion notes
- Completed behavior decisions for parser, header level/default, and separator placement.
- Mapped decisions to PRD functional requirements 1–10.
- Ready for implementation in Task 02.
