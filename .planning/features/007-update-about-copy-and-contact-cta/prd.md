---
type: prd
feature_id: 007
feature_slug: update-about-copy-and-contact-cta
status: completed
change_type: feature
version_bump: minor
version_targets:
  - app/Cargo.toml
  - app/package.json
created: 2026-05-13
updated: 2026-05-13
---

# Product Requirements Document (PRD): Update About Copy and Add Contact CTA

## 1. Introduction / Overview
Update the existing `#about` section on the single-page landing page.

The current placeholder paragraph in the about card should be replaced with real copy. A contact button should be added below the about text. Clicking the button should smoothly scroll the user to the existing `#contact` section on the same page.

This feature should reuse the current layout and visual design. It is a content and interaction update, not a redesign.

## 2. Goals
- Replace the current placeholder about text with the provided final copy.
- Add a clear contact call-to-action below the about text.
- Make the new button smoothly scroll to the existing contact section.
- Preserve the current landing page structure and styling.

## 3. User Stories
- As a visitor, I want to quickly understand what the site owner does.
- As a visitor, I want an obvious next step after reading the about section.
- As a visitor, I want the contact button to take me directly to the contact section without leaving the page.
- As the site owner, I want to replace placeholder copy with meaningful text without changing the page design.

## 4. Functional Requirements
1. The home page must continue to include the existing `#about` section.
2. The current placeholder about paragraph must be replaced with this exact text:
   - `At home and at work, I build infrastructure, observability, and CI/CD systems across cloud and bare-metal environments.`
3. The new about text must appear in the same content area where the placeholder about text currently appears.
4. A new button must be added below the about text inside the existing about content block.
5. The button must be visually consistent with the current landing page design system.
6. The button must link to the existing `#contact` section on the same landing page.
7. Activating the button must smoothly scroll the page to the contact section.
8. The existing `#contact` section must remain the destination for the new button.
9. The existing page layout, image placement, and section structure must remain unchanged unless required for button spacing.
10. The existing top navigation links for `About` and `Contact` must continue to work.
11. The page must remain usable on mobile and desktop after the update.

## 5. Technical Requirements
- Implement the change in the existing Dioxus SSR landing page code.
- Reuse the existing component and styling approach already present in the repo.
- Do not introduce a new route, modal, or separate contact page.
- Use in-page anchor navigation to target the existing `#contact` section.
- Implement smooth scrolling using the simplest maintainable approach that fits the current app.
- Keep the change localized to the landing page unless a shared style update is truly required.

## 6. Non-Goals (Out of Scope)
- Redesigning the about section.
- Rewriting the contact section content.
- Adding a contact form.
- Changing social links.
- Changing the page information architecture.
- Adding new sections to the landing page.

## 7. Design Considerations
- Keep the existing about card layout.
- Keep the current visual hierarchy: heading, body text, then action.
- The new button should feel like a natural part of the existing design rather than a new pattern.
- Spacing under the paragraph should be clean and readable.

## 8. Technical Considerations
- The current landing page already includes stable `#about` and `#contact` section IDs, so the new button should reuse them.
- Smooth scrolling behavior should not break normal anchor-link behavior.
- The implementation should stay easy for a junior developer to trace and update later.
- If global smooth-scrolling styles already exist, reuse them instead of adding duplicate logic.

## 9. Release / Versioning Impact
- Change type: feature
- Required version bump: minor
- Likely version targets:
  - app/Cargo.toml
  - app/package.json

## 10. Success Metrics
- The about section shows the new provided text instead of placeholder text.
- A contact button appears directly below the about text.
- Clicking the button smoothly scrolls to the contact section.
- The landing page keeps its current design and remains responsive.

## 11. Open Questions
- What exact label should appear on the new button? Default suggestion: `Contact`.
- No blocking layout or routing questions remain for planning.
