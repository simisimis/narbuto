---
type: prd
feature_id: 005
feature_slug: add-theme-label-to-selector
status: completed
created: 2026-05-12
updated: 2026-05-12
---

# Product Requirements Document (PRD): Add Theme Label to Theme Selector

## 1. Introduction / Overview
The app already has a theme selector dropdown. This feature improves the top header so navigation is clearer and the theme control is easier to recognize without adding clutter.

Final shipped behavior:
- The header stays on one row.
- `Narbuto` is left-aligned.
- `Journal` is centered.
- The theme selector stays on the right.
- A palette emoji appears immediately to the left of the theme dropdown on all device sizes.
- Header navigation links visibly indicate both clickability and the current active section.

This behavior is implemented in the shared header/theme selector so it applies consistently across the app.

## 2. Goals
- Make the theme selector easier to understand.
- Make top-level navigation clearer and easier to scan.
- Improve usability without adding visual clutter.
- Keep the shared header and theme selector reusable across the app.
- Preserve accessibility.

## 3. User Stories
- As a user, I want to immediately understand what the theme dropdown does.
- As a user, I want to tell which top-level section I am currently viewing.
- As a user, I want header links to look clickable.
- As a developer, I want the shared header and theme selector behavior to be defined once and reused everywhere.

## 4. Functional Requirements
1. The theme selector must display a theme cue to the left of the dropdown.
2. The theme cue must be a palette emoji on all device sizes.
3. The emoji must appear immediately to the left of the dropdown.
4. The top header must remain on a single horizontal row.
5. `Narbuto` must remain left-aligned in the header.
6. `Journal` must appear centered in the header.
7. The dropdown must remain aligned to the right side of the header.
8. Top-level navigation links must visibly look clickable.
9. The current active top-level section must be visually indicated.
10. The theme selector must remain accessible for screen readers.
11. This behavior must be implemented in the shared header/theme selector structure so it applies to all current and future placements.
12. Existing theme selection behavior must remain unchanged.
13. Existing theme persistence behavior must remain unchanged.

## 5. Technical Requirements
- Update the shared header/theme selector components rather than patching one page only.
- Use the existing design system and styling approach already used in the app.
- Keep the palette emoji as a lightweight built-in cue instead of adding a new icon library.
- Preserve current DOM behavior for the select control, including its current ID and theme-changing script integration, unless a safe refactor is required.
- Preserve a stable active-section signal in markup for accessibility and tests.

## 6. Non-Goals (Out of Scope)
- Redesigning the theme selector dropdown itself.
- Changing available theme options.
- Changing theme persistence logic.
- Adding a full icon library solely for this feature, unless one already exists in the project.

## 7. Design Considerations
- The label should feel lightweight and not compete with primary navigation.
- The header layout should remain easy to scan at a glance.
- The selector cue should stay compact.
- Spacing between emoji and dropdown should be visually balanced.
- Active navigation state should be visible without overpowering the rest of the header.

## 8. Technical Considerations
- The component lives in shared UI header code and should be updated there.
- Accessibility should include either a linked label, `aria-label`, or another equivalent accessible naming pattern.
- If an emoji is used, confirm it does not create inconsistent sizing or alignment across platforms.
- Header alignment must remain stable without wrapping core navigation items onto multiple lines.
- Active-state styling should remain deterministic and testable in SSR output.

## 9. Success Metrics
- Theme selector remains visually recognizable and compact.
- Header items remain on one line.
- Users can identify both the theme control and the current top-level section without guessing.
- No regressions in theme selection or persistence.
- Shared component behavior stays consistent across all placements.

## 10. Open Questions
- No open questions at this time.
