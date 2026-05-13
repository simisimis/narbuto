---
type: task
feature_id: 008
feature_slug: hero-word-swap-animation-primitives
task_id: 03
task_slug: implement-typewriter-swap-effect
status: completed
created: 2026-05-13
updated: 2026-05-13
---

# Task 03: Implement typewriter swap effect

## Objective
Add the third looping prototype behavior so the final hero word pair uses a typewriter-style swap between `under3` and `about3`.

## Context links
- PRD: `../prd.md`
- Task overview: `../tasks.md`

## Scope
### In scope
- Implement the typewriter-style animation for `under3` ↔ `about3`.
- Include erase and re-type behavior if needed to make the effect legible.
- Keep width handling stable enough that the hero does not jitter badly.

### Out of scope
- Final reduced-motion handling.
- Reworking fade or slide logic unless a blocking issue is found.
- Adding user controls.

## Step checklist
- [x] Define the typewriter sequence for swapping between the two words.
- [x] Implement the looping animation in a way that remains understandable for junior developers.
- [x] Reserve or constrain width so the prototype remains visually stable.
- [x] Confirm the typewriter effect does not harm overall hero readability.

## Acceptance criteria
- Prototype 3 visibly alternates between `under3` and `about3` using a typewriter-style effect.
- The typewriter effect loops automatically.
- The hero layout remains usable while the typewriter animation runs.
- The implementation is easy to trace and tune in code.

## Implementation notes
- A simple character index and direction model is acceptable if it stays readable.
- Consider a cursor only if it improves clarity without adding much complexity.
- Favor deterministic timing over overly clever sequencing.

## Completion notes
- Added a dedicated `runTypewriterSwap()` loop in `landing_animation_script()` for Prototype 3 (`under3 ↔ about3`).
- Implemented deterministic erase-then-type timing with clear tunable constants.
- Added a lightweight cursor style (`border-right`) on the animated typewriter word.
- Reused the existing fixed word slot width to avoid visible layout jitter.
- Verified with `cd app && cargo test`.
