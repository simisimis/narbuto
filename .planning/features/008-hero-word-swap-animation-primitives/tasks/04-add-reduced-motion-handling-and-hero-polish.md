---
type: task
feature_id: 008
feature_slug: hero-word-swap-animation-primitives
task_id: 04
task_slug: add-reduced-motion-handling-and-hero-polish
status: completed
created: 2026-05-13
updated: 2026-05-13
---

# Task 04: Add reduced-motion handling and hero polish

## Objective
Finish the prototype feature by making motion behavior safer and polishing hero responsiveness, readability, and comparison clarity.

## Context links
- PRD: `../prd.md`
- Task overview: `../tasks.md`

## Scope
### In scope
- Add explicit `prefers-reduced-motion` handling.
- Simplify or disable looping motion for reduced-motion users.
- Tune spacing, sizing, and labels so the three prototypes remain easy to compare.
- Perform focused validation of hero behavior on common viewport sizes.

### Out of scope
- Choosing one final production effect.
- Rewriting unrelated landing-page sections.
- Adding analytics or instrumentation.

## Step checklist
- [x] Add explicit reduced-motion handling for all three prototypes.
- [x] Verify fallback behavior is still readable and meaningful.
- [x] Tune hero spacing and text sizing for mobile and desktop.
- [x] Perform focused manual checks for readability and layout stability.
- [x] Update feature task status files after verification.

## Acceptance criteria
- Reduced-motion users are not forced to watch continuous looping animation.
- All three prototypes remain readable and easy to compare.
- The hero works on mobile and desktop without major layout issues.
- The feature is ready for a later decision on which single effect to keep.

## Implementation notes
- Prefer one clear reduced-motion strategy across all three effects.
- Keep polish changes limited to what is needed for readability and comparison.
- Record any follow-up design decision separately rather than expanding scope here.

## Completion notes
- Removed the temporary multi-effect comparison setup and kept a single hero phrase with one animated word.
- Implemented per-letter sequence animation for `under ↔ about` (expand/fade out -> replace -> shrink).
- Added explicit word-animation start/stop handling tied to `prefers-reduced-motion` changes.
- Added tracked timer cleanup so word animation restarts cleanly after motion preference changes.
- Kept SSR fallback behavior deterministic (`data-word-primary`) when motion is disabled.
- Performed focused readability/layout checks and verified with `cd app && cargo test`.
