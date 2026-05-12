---
type: task
feature_id: 006
feature_slug: initial-portfolio-landing-page
task_id: 05
task_slug: implement-the-client-side-canvas-falling-block-background-animation
status: completed
created: 2026-05-12
updated: 2026-05-12
---

# Task 05: Implement the client-side canvas falling-block background animation

## Objective
Add the home-page client-side canvas background animation so it communicates constant building in progress without feeling like a literal game.

## Context links
- `../prd.md`
- `../tasks.md`

## Scope
### In scope
- Implement the full-page home background animation in a browser-mounted canvas.
- Use slow-falling tetromino-like or polyomino-like shapes.
- Support stacking, collisions, fading, and resize behavior.
- Keep the animation behind the content.
- Respect reduced-motion behavior.
- Keep readability and performance acceptable.

### Out of scope
- Playable game logic.
- Dioxus WASM animation implementations.
- Decorative animation on unrelated pages unless needed by the agreed design.

## Step checklist
- [x] Implement the client-side canvas animation layer on the home page.
- [x] Ensure the pieces feel abstract rather than arcade-like.
- [x] Ensure stacking, collisions, fading, and resize behavior work acceptably.
- [x] Ensure the content remains readable above the motion.
- [x] Add reduced-motion handling and lightweight validation for behavior and regressions.

## Acceptance criteria
- The home page shows slow-falling block-like motion in the full background canvas layer.
- The result suggests ongoing building rather than a game screen.
- Stacking, collisions, fading, and resize behavior work without obvious breakage.
- The page remains readable and usable.
- Reduced-motion handling is present.

## Implementation notes
- Use client-side JavaScript with `requestAnimationFrame` rather than Dioxus WASM.
- Use muted shapes, restrained speed, and low visual noise.
- Avoid scoreboard-like or line-clear-like behavior.
- Handle resize, hidden-tab behavior, and device pixel ratio deliberately.

## Completion notes
- Added an inline browser-only canvas animation script to the home page.
- Implemented slow-falling tetromino-like pieces with stacking, collision checks, fade-out behavior, resize resets, and hidden-tab pause handling.
- Added reduced-motion support so the canvas stays disabled when motion should be minimized.
- Kept the animation behind the content and intentionally low-contrast.
- Verified SSR output and route behavior with `cargo test`, and rebuilt generated CSS after adding the canvas fade-in utility class.
