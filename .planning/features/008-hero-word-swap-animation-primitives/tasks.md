---
type: task-overview
feature_id: 008
feature_slug: hero-word-swap-animation-primitives
status: completed
change_type: feature
version_bump: minor
version_targets:
  - app/Cargo.toml
  - app/package.json
created: 2026-05-13
updated: 2026-05-13
---

# Tasks: Hero Word Swap Animation Prototypes

## Overview
Break the hero word-swap prototype feature into small, reviewable steps. Keep the work focused on the landing-page hero and make the three animation styles easy to compare.

## Release metadata
- Change type: feature
- Required version bump: minor
- Likely version targets:
  - app/Cargo.toml
  - app/package.json

## Task table
| ID | Status | Title | Path |
| --- | --- | --- | --- |
| 01 | completed | Build hero prototype layout and SSR fallback | `.planning/features/008-hero-word-swap-animation-primitives/tasks/01-build-hero-prototype-layout-and-ssr-fallback.md` |
| 02 | completed | Implement fade and slide swap effects | `.planning/features/008-hero-word-swap-animation-primitives/tasks/02-implement-fade-and-slide-swap-effects.md` |
| 03 | completed | Implement typewriter swap effect | `.planning/features/008-hero-word-swap-animation-primitives/tasks/03-implement-typewriter-swap-effect.md` |
| 04 | completed | Add reduced-motion handling and hero polish | `.planning/features/008-hero-word-swap-animation-primitives/tasks/04-add-reduced-motion-handling-and-hero-polish.md` |

## Current active task
- none (completed)

## Context loading rules
- Always load `.planning/features/008-hero-word-swap-animation-primitives/prd.md` first.
- Always load this overview file before working on a task.
- Load only the active task file unless a direct dependency requires the next one.
- Read only code and assets needed for the active task.
- Keep changes minimal and scoped to this feature.
- Update task status, overview status, and PRD status as progress changes.

## Completion rule
- When the last planned task is completed, `work-task` should mark this overview as `completed`, mark `prd.md` as `completed`, and perform the required version bump in:
  - `app/Cargo.toml`
  - `app/package.json`
