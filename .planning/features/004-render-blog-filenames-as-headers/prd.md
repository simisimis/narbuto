---
type: prd
feature_id: 004
feature_slug: render-blog-filenames-as-headers
status: draft
created: 2026-05-12
updated: 2026-05-12
---

# Product Requirements Document (PRD): Render Blog File Names as Section Headers

## 1. Introduction / Overview
When generating one static HTML page from multiple blog post markdown files, each file’s name should be shown as a section header in the output. A separator line should appear between file sections.

Source files follow this naming pattern:
- `{1..n}-{header}.md` (example: `1-intro-to-k8s.md`)

The displayed header text must be derived from the file name by removing:
- the numeric prefix and dash (`1-`, `2-`, etc.)
- the `.md` extension

## 2. Goals
- Make merged HTML output easier to scan by showing clear section titles.
- Preserve source ordering by file sequence number.
- Add a visual separator between sections.

## 3. User Stories
- As a content author, I want each merged section to show its source file title so readers can identify boundaries.
- As a reader, I want a separator between sections so the page is easier to read.
- As a maintainer, I want this behavior to run automatically during merge/render without extra flags.

## 4. Functional Requirements
1. The renderer must process markdown files named `{number}-{header}.md`.
2. The renderer must apply this behavior by default for every merge/render run (no flag required).
3. For each input file, the renderer must extract section title text from the file name by:
   - removing the leading `{number}-`
   - removing the trailing `.md`
4. The renderer must insert the extracted title at the start of that file’s rendered section.
5. Header level must be configurable as either `h1` or `h2`.
6. If no header level is configured, default must be `h1`.
7. The renderer must place a separator line between consecutive file sections in output HTML.
8. The separator must not appear before the first section.
9. The separator must not appear after the last section.
10. Duplicate title handling is not required.

## 5. Technical Requirements
- Input files are markdown (`.md`) and follow repository-managed unique names.
- Filename parsing must support multi-digit prefixes (e.g., `10-deep-dive.md`).
- Output must be valid static HTML.
- Separator line must be rendered as a visible HTML divider (e.g., `<hr>` or equivalent).

## 6. Non-Goals (Out of Scope)
- Detecting or resolving duplicate extracted titles.
- Supporting file types other than `.md` for this feature.
- Advanced title transformation (e.g., converting hyphens to title case), unless already done elsewhere.
- Adding manual per-file title overrides.

## 7. Design Considerations
- Keep section headers visually consistent across all merged files.
- Keep separator styling simple and readable in default theme.
- Ensure separators do not create noisy spacing.

## 8. Technical Considerations
- Define where `h1`/`h2` choice is configured (existing config or new setting).
- Ensure ordering logic remains tied to filename prefix or existing merge order behavior.
- Ensure HTML escaping/sanitization remains correct for derived header text.

## 9. Success Metrics
- 100% of merged markdown files render with a filename-derived header.
- 100% of adjacent file boundaries render exactly one separator line.
- No regressions in existing static page generation flow.

## 10. Open Questions
- Should extracted header text keep hyphens (`intro-to-k8s`) or be display-formatted (`Intro to K8s`)?
- Should separator be fixed to `<hr>` or theme-configurable?
