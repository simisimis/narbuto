---
type: task
feature_id: 008
feature_slug: hero-word-swap-animation-primitives
task_id: 02
task_slug: implement-fade-and-slide-swap-effects
status: completed
created: 2026-05-13
updated: 2026-05-13
---

# Task 02: Implement fade and slide swap effects

## Objective
Add the first two looping prototype behaviors so one hero word pair uses fade animation and another uses slide or vertical swap animation.

## Context links
- PRD: `../prd.md`
- Task overview: `../tasks.md`

## Scope
### In scope
- Implement looping swap behavior for `under1` ↔ `about1` using fade.
- Implement looping swap behavior for `under2` ↔ `about2` using slide or vertical movement.
- Keep timing values easy to tune.
- Prevent obvious layout breakage during the swap.

### Out of scope
- Typewriter behavior.
- Reduced-motion final handling.
- Broad hero redesign.

## Step checklist
- [x] Choose the simplest maintainable animation approach for the first two effects.
- [x] Implement fade swapping for Prototype 1.
- [x] Implement slide or vertical swapping for Prototype 2.
- [x] Ensure both effects loop automatically.
- [x] Check that surrounding hero layout stays stable during both animations.

## Acceptance criteria
- Prototype 1 visibly alternates between `under1` and `about1` using fade.
- Prototype 2 visibly alternates between `under2` and `about2` using slide or vertical swap.
- Both animations start automatically and loop continuously.
- The hero remains readable while both animations run.

## Implementation notes
- Prefer shared timing/state helpers if they reduce duplication without hiding behavior.
- Keep CSS or JS for each effect easy to trace from the hero markup.
- Avoid premature abstraction if only three prototypes exist.

## Completion notes
- Added `data-word-*` attributes in hero prototype markup to make the word pairs/effects targetable by client script.
- Implemented JS loop for Prototype 1 (`Fade`) and Prototype 2 (`Slide`) with explicit swap timing.
- Kept timing/effect logic localized and easy to tune in `landing_animation_script()`.
- Verified with `cd app && cargo test`.
