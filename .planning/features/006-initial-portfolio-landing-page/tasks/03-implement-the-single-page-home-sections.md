---
type: task
feature_id: 006
feature_slug: initial-portfolio-landing-page
task_id: 03
task_slug: implement-the-single-page-home-sections
status: completed
created: 2026-05-12
updated: 2026-05-12
---

# Task 03: Implement the single-page home sections

## Objective
Build the new home page as one SSR page with a landing hero, an about section, and a contact section.

## Context links
- `../prd.md`
- `../tasks.md`

## Scope
### In scope
- Replace the current home-page structure.
- Keep the landing hero at the top.
- Add `#about` and `#contact` sections.
- Keep the page intentionally concise.
- Add the structural background layer and mount stage needed for the later canvas animation.

### Out of scope
- Implementing the moving animation behavior.
- Building a separate about route.
- Journal redesign.

## Step checklist
- [x] Replace the current home-page markup.
- [x] Keep the landing headline in place.
- [x] Add `#about` and `#contact` anchor sections.
- [x] Keep the about and contact content intentionally short.
- [x] Add the full-page background stage and canvas mount target behind the content.

## Acceptance criteria
- `/` is a single scrollable page with clear sections.
- `#about` and `#contact` exist as stable anchors.
- The home page stays concise.
- The page is ready for the later client-side canvas falling-block animation task.

## Implementation notes
- Keep the text content small and deliberate.
- Treat the background stage as part of the page shell, not a boxed card.
- Keep DOM structure clear so the later canvas layer can mount behind it without changing the copy structure.

## Completion notes
- Replaced the old landing markup with a single scrollable home-page structure.
- Kept the main landing headline at the top and added `#about` and `#contact` sections below it.
- Kept the about and contact sections intentionally short, including a temporary photo placeholder area.
- Added `landing-background-stage`, `landing-canvas`, and `landing-canvas-mount` for the later canvas animation task.
- Verified UI and routing behavior with `cargo test`.
