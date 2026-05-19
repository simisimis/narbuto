---
type: prd
feature_id: 011
feature_slug: journal-markdown-commonmark-support
status: completed
change_type: feature
version_bump: minor
version_targets:
  - app/Cargo.toml
created: 2026-05-19
updated: 2026-05-19
---

# Product Requirements Document (PRD): Journal Markdown CommonMark Support

## 1. Introduction / Overview
Journal markdown content is currently rendered to static HTML with heading support, but other common markdown syntax is not rendered correctly.

This feature adds proper markdown rendering for **journal pages only**, using CommonMark basics so journal entries display as expected.

## 2. Goals
- Render common markdown syntax in journal pages, not just headings.
- Keep behavior predictable and consistent across all journal entries.
- Improve readability of published journal content.

## 3. User Stories
- As a reader, I want bullet and numbered lists to render correctly so content structure is clear.
- As a reader, I want blockquotes to render correctly so quoted text is visually distinct.
- As an author, I want common markdown syntax to work in journal files without custom formatting workarounds.

## 4. Functional Requirements
1. Journal markdown-to-HTML conversion must support CommonMark basics:
   - Headings
   - Paragraphs
   - Unordered lists (`-`, `*`)
   - Ordered lists (`1.`, `2.`)
   - Blockquotes (`>`)
   - Links
   - Emphasis (`*italic*`, `**bold**`)
   - Fenced code blocks
   - Inline code
2. Existing heading rendering must continue to work.
3. Rendering changes must apply only to journal pages in this scope.
4. Raw HTML inside markdown must be sanitized before output.
5. If markdown input is malformed, renderer should still produce valid HTML output (best-effort parse; no crash).
6. Markdown images must render for journal pages, including relative image links (for example `![alt](./assets/image.jpg)`) by copying referenced assets locally and rendering local static URLs.

## 5. Technical Requirements
- Use one deterministic markdown parser configuration for journal rendering.
- Avoid custom, ad-hoc regex parsing for markdown structures.
- Add/extend automated tests covering each required markdown syntax item.
- Keep generated HTML stable enough for snapshot/fixture-based verification where practical.
- Download referenced journal image assets and serve them from local static storage to avoid runtime dependency on GitHub raw URLs/quota.

## 6. Non-Goals (Out of Scope)
- GitHub-Flavored Markdown extras (tables, task lists, strikethrough).
- Applying this change to blog or other markdown content types.
- WYSIWYG authoring tools.
- Visual redesign of journal page CSS styles.

## 7. Design Considerations
- Keep current journal look and feel; this feature is about correct structure rendering first.
- Ensure list and quote elements map to semantic HTML tags (`ul`, `ol`, `li`, `blockquote`).

## 8. Technical Considerations
- Sanitization rules must preserve safe markdown output while blocking unsafe HTML/script injection.
- Existing journal fixtures/content may need updates if previous output was structurally incorrect.
- Parser/library choice should be maintainable and well-supported in the current stack.
- Local asset copy flow must handle path traversal safely and keep asset paths scoped to each project directory.

## 9. Release / Versioning Impact
- Change type: feature
- Required version bump: minor
- Likely version targets:
  - app/Cargo.toml

## 10. Success Metrics
- Journal pages render required CommonMark basics correctly in local build output.
- Automated tests pass for required markdown cases.
- No regressions in heading rendering.

## 11. Open Questions
- Should safe inline HTML tags (for example `<br>`) be allowed, or should all raw HTML be sanitized/stripped?
- Should we add visual regression snapshots for representative journal entries?