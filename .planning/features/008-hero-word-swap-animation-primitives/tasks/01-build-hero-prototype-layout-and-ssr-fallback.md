---
type: task
feature_id: 008
feature_slug: hero-word-swap-animation-primitives
task_id: 01
task_slug: build-hero-prototype-layout-and-ssr-fallback
status: completed
created: 2026-05-13
updated: 2026-05-13
---

# Task 01: Build hero prototype layout and SSR fallback

## Objective
Replace the single static hero headline with a comparison layout that can hold three separate word-swap prototypes while keeping the page readable before client-side animation runs.

## Context links
- PRD: `../prd.md`
- Task overview: `../tasks.md`

## Scope
### In scope
- Update the hero markup to show three prototype headline rows or cards.
- Add clear labels or structure so each prototype can be identified.
- Keep sensible static fallback text visible in SSR output.
- Reserve enough layout space to reduce text jump during later animation work.

### Out of scope
- Implementing live animation timing.
- Reduced-motion behavior details.
- Final visual polish outside the hero comparison layout.

## Step checklist
- [x] Inspect the current hero component and identify the smallest safe layout change.
- [x] Replace the single headline with three prototype slots based on the PRD.
- [x] Add clear labels or grouping so the three effects are easy to compare.
- [x] Keep static word content visible before any animation logic runs.
- [x] Verify the hero still reads well on mobile and desktop widths.

## Acceptance criteria
- The home-page hero no longer shows only one static headline.
- Three prototype presentation areas are visible in the hero.
- Each prototype shows the correct placeholder word pair context from the PRD.
- The page remains readable without requiring JavaScript-driven animation.
- The new layout is ready for later tasks to attach effect-specific behavior.

## Implementation notes
- Prefer a simple reusable hero text block if duplication starts to obscure the code.
- Keep the word strings easy to find and update.
- Avoid introducing new dependencies for layout alone.

## Completion notes
- Added reusable hero prototype data and a small SSR card renderer in `app/src/ui/pages.rs`.
- Replaced the single hero headline with a three-card comparison layout showing static `under1/2/3` words and `about1/2/3` swap targets.
- Verified with `cd app && cargo test`.
