---
type: task
feature_id: 006
feature_slug: initial-portfolio-landing-page
task_id: 04
task_slug: add-static-profile-photo-handling-and-refine-the-about-section
status: completed
created: 2026-05-12
updated: 2026-05-12
---

# Task 04: Add static profile photo handling and refine the about section

## Objective
Add a real profile photo path and finish the concise about section layout.

## Context links
- `../prd.md`
- `../tasks.md`

## Scope
### In scope
- Add or document a static asset location for the profile photo.
- Wire the about section to use the profile photo.
- Keep the about section layout to photo plus short placeholder text.
- Keep the section responsive.

### Out of scope
- Long biography content.
- Contact forms or resume downloads.
- Animation behavior.

## Step checklist
- [x] Add static photo asset handling.
- [x] Use the profile photo in the about section.
- [x] Keep the about text short and placeholder-oriented.
- [x] Check mobile and desktop layout behavior.
- [x] Keep the implementation easy to update later.

## Acceptance criteria
- The about section uses a static photo asset.
- The photo strategy is simple and maintainable.
- The about section stays concise and visually clean.
- The layout remains responsive.

## Implementation notes
- Prefer a path like `app/static/images/profile.jpg` served from `/static/images/profile.jpg`.
- Keep the section layout simple: image on one side, short text on the other.
- Avoid turning this into a resume block.

## Completion notes
- Added a source-managed placeholder image at `app/static/images/profile-placeholder.svg`.
- Added app-side serving for `/static/images/profile-placeholder.svg` and wired the about section to use it.
- Kept the about text concise and placeholder-oriented.
- Verified the asset route and page rendering with `cargo test`.
- The real photo can later replace the placeholder asset without changing the section structure.
