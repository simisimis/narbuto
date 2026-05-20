---
type: prd
feature_id: 012
feature_slug: project-assets-copy-all-file-types
status: completed
change_type: bugfix
version_bump: patch
version_targets:
  - app/Cargo.toml
created: 2026-05-20
updated: 2026-05-20
---

# Product Requirements Document (PRD): Copy Linked Project Asset Files for All File Types

## 1. Introduction / Overview
The project repo parser currently rewrites local image links and caches images, but non-image linked assets (for example PDF/text files) were not handled consistently, causing broken local links.

This bugfix uses a link-driven approach: when parsing markdown, local `./assets/...` links are fetched, cached under static journal assets, and rewritten to local static paths.

## 2. Goals
- Handle linked local `./assets/...` files for all file types.
- Keep copied files in `static/journal-assets/<slug>/assets/`.
- Rewrite local links for both image and non-image markdown links.
- Warn and continue when a referenced local asset cannot be fetched.

## 3. User Stories
- As a reader, I want non-image attachments (PDF/txt/etc.) to open correctly.
- As an author, I want linked local assets to work without extra manual steps.
- As an operator, I want parser failures avoided when a linked local file is missing.

## 4. Functional Requirements
1. While parsing project markdown files, detect local links in both `![...](...)` and `[...](...)` forms.
2. For local links under `./assets/...`, fetch the referenced file and cache it to `static/journal-assets/<slug>/assets/...`.
3. Preserve relative path structure under `assets`.
4. Rewrite successfully cached local links to `/static/journal-assets/<slug>/assets/...`.
5. If a referenced local asset fetch fails, log a warning and continue processing; keep original link unchanged.
6. External/absolute links and local links outside `./assets/...` must not be rewritten.

## 5. Technical Requirements
- Remove image-only behavior by handling all linked file extensions.
- Keep deterministic, safe path normalization and path traversal protection.
- Keep writes scoped to `static/journal-assets/<slug>/assets/`.
- Add or update automated tests for:
  - non-image linked file rewrite behavior,
  - warning-and-continue on missing referenced files,
  - no rewrite for non-`assets` local links and external links.

## 6. Non-Goals (Out of Scope)
- Recursive copying of the whole `assets` directory.
- Changing behavior of unrelated parsers/importers.
- Strict/fail-fast mode for missing linked files.

## 7. Design Considerations
- No UI changes required.
- Keep markdown authoring unchanged.

## 8. Technical Considerations
- Keep destination path scoped by slug to avoid collisions.
- Deduplicate repeated identical asset references in one markdown document.
- Keep warning logs concise and actionable.

## 9. Release / Versioning Impact
- Change type: bugfix
- Required version bump: patch
- Likely version targets:
  - app/Cargo.toml

## 10. Success Metrics
- Non-image linked local assets resolve to local static files.
- Existing image behavior is not regressed.
- Missing linked assets produce warnings and do not fail parsing.

## 11. Open Questions
- Should local links outside `./assets` be supported in follow-up work?