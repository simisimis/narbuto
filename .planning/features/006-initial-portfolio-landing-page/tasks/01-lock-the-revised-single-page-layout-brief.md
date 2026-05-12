---
type: task
feature_id: 006
feature_slug: initial-portfolio-landing-page
task_id: 01
task_slug: lock-the-revised-single-page-layout-brief
status: completed
created: 2026-05-12
updated: 2026-05-12
---

# Task 01: Lock the revised single-page layout brief

## Objective
Translate the updated single-page direction into an implementation-ready brief so the code work follows the right structure.

## Context links
- `../prd.md`
- `../tasks.md`

## Scope
### In scope
- Confirm the route split between `/` and `/journal`.
- Confirm the shared header layout.
- Confirm the anchor-link behavior for `About` and `Contact`.
- Confirm the home-page section structure.
- Confirm the photo asset approach.
- Confirm the animation concept and its boundaries.

### Out of scope
- Implementing routes or sections.
- Final copywriting polish beyond working text.
- Pixel-perfect design exploration beyond the agreed structure.

## Step checklist
- [x] Review the revised PRD after the direction change.
- [x] Confirm the information architecture and header layout.
- [x] Confirm the home-page sections and anchor targets.
- [x] Confirm the photo asset strategy.
- [x] Update planning docs if any final planning adjustments are needed.

## Acceptance criteria
- The route structure is clear and implementation-ready.
- The shared header structure is clear and implementation-ready.
- The home-page sections are clearly separated in purpose.
- The photo asset approach is clear and implementation-ready.
- The animation concept and delivery approach are clear enough to implement later without guessing.

## Implementation notes
- Keep the home page minimal.
- Keep the about section concise and visual rather than wordy.
- Keep the contact section simple.
- Use SSR for the readable home-page shell and client-side canvas JavaScript for the background animation.
- Prefer a simple static asset path for the profile photo.

## Completion notes
- Confirmed the route split as `/` for the single-page home and `/journal` for project notes.
- Confirmed the shared header as `Simonas Narbutas` on the left with `About | Contact | Journal | 🎨` on the right.
- Confirmed `About` and `Contact` should use `/#about` and `/#contact` anchor navigation on the home page.
- Confirmed the about section should stay concise: photo on one side and short placeholder text on the other.
- Confirmed the preferred photo asset path as `app/static/images/profile.jpg`, served from `/static/images/profile.jpg`.
- Confirmed the animation remains a browser-only client-side canvas layer behind the SSR home-page shell.
