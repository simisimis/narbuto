---
type: prd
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

# Product Requirements Document (PRD): Hero Word Swap Animation Prototypes

## 1. Introduction / Overview
Update the landing-page hero so the highlighted word can animate by swapping back and forth.

The current hero headline uses the word `under` in the phrase `Life's under construction`.

For the first implementation, this feature should create **three separate hero text animation prototypes** so the team can compare effects side by side. Each prototype should swap between a different placeholder word pair:
- `under1` ↔ `about1`
- `under2` ↔ `about2`
- `under3` ↔ `about3`

Each prototype should use a different animation style:
- Prototype 1: fade in/out
- Prototype 2: slide or vertical swap
- Prototype 3: typewriter effect

All three prototypes should loop continuously.

## 2. Goals
- Add animated word swapping to the landing hero area.
- Replace the current static word behavior with looping animated behavior.
- Create three distinct animation prototypes in one implementation pass.
- Make it easy to compare the three animation styles.
- Keep the hero readable and usable on desktop and mobile.

## 3. User Stories
- As a visitor, I want the hero text to feel more alive and intentional.
- As a visitor, I want the animation to be readable, not distracting.
- As the site owner, I want to compare three animation effects before choosing one final direction.
- As the site owner, I want the animated words to keep swapping automatically without user input.

## 4. Functional Requirements
1. The landing page hero must remain on the home page at `/`.
2. The hero must include three visible animation prototypes during the initial implementation.
3. Each prototype must show a headline variant based on the existing `Life's ... construction` pattern.
4. Prototype 1 must swap the word `under1` with `about1`.
5. Prototype 2 must swap the word `under2` with `about2`.
6. Prototype 3 must swap the word `under3` with `about3`.
7. Each prototype must continuously alternate between its two words.
8. Prototype 1 must use a fade in/out animation.
9. Prototype 2 must use a slide or vertical word-swap animation.
10. Prototype 3 must use a typewriter-style animation.
11. All three animations must start automatically when the page loads.
12. All three animations must loop forever unless reduced-motion behavior disables or simplifies them.
13. The animated word area must not cause major layout shifting during swaps.
14. The hero text must remain readable while the animation is running.
15. The page must remain usable on mobile and desktop.
16. The current static hero headline must be replaced or adapted so the three prototypes are clearly visible in the hero area.
17. The prototype labels or layout must make it obvious which animation is which if the comparison would otherwise be confusing.

## 5. Technical Requirements
- Implement the feature in the existing Dioxus SSR app.
- Keep the initial HTML readable before any client-side animation starts.
- Use the simplest maintainable implementation that fits the current codebase.
- Keep the animation logic understandable for junior developers.
- Reuse existing styling patterns where possible.
- Respect `prefers-reduced-motion` by disabling or simplifying the looping animations.
- Avoid introducing heavy animation libraries unless clearly necessary.
- Keep the prototype word values easy to change in code.
- Keep the animation timing values easy to tune in code.

## 6. Non-Goals (Out of Scope)
- Choosing the final single production animation variant.
- Rewriting the whole hero section.
- Changing the rest of the landing-page copy.
- Adding user controls for play, pause, or speed.
- Adding complex timeline tooling or external animation systems.

## 7. Design Considerations
- The hero should still feel clean and intentional.
- The three prototypes should be easy to compare at a glance.
- Motion should feel polished, not noisy.
- The animated word should remain the visual focus, not the container around it.
- Spacing should prevent overlap or jitter between headline states.

## 8. Technical Considerations
- The current hero text is rendered in SSR output, so fallback text should remain sensible if JavaScript does not run.
- Typewriter animation may require special care to avoid width jitter; reserve enough space for the longer word in each pair.
- Continuous looping should be lightweight and should not create unnecessary re-renders.
- Reduced-motion handling should be explicit and testable.
- If the three prototypes are implemented as reusable components, their shared API should stay very small and obvious.

## 9. Release / Versioning Impact
- Change type: feature
- Required version bump: minor
- Likely version targets:
  - app/Cargo.toml
  - app/package.json

## 10. Success Metrics
- The home-page hero shows three visible word-swap prototypes.
- Each prototype loops automatically.
- Each prototype uses the intended word pair and animation effect.
- The hero remains readable on common desktop and mobile viewport sizes.
- Reduced-motion users are not forced to watch continuous animation.

## 11. Open Questions
- After comparison, should the final product keep all three variants visible or reduce to one chosen variant?
- Should the prototype words remain `under1/about1`, `under2/about2`, and `under3/about3`, or should they later be replaced with real copy?
- Should the three prototypes appear stacked vertically, side by side, or in another comparison layout?
