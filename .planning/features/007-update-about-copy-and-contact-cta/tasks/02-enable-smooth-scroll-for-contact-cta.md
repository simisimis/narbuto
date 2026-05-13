---
type: task
feature_id: 007
feature_slug: update-about-copy-and-contact-cta
task_id: 02
task_slug: enable-smooth-scroll-for-contact-cta
status: completed
created: 2026-05-13
updated: 2026-05-13
---

# Task 02: Enable smooth scrolling for in-page CTA navigation

## Objective
Ensure smooth scrolling applies to the landing page in-page anchors for both `#about` and `#contact`, including the new About-section CTA and the existing header navigation.

## Context links
- PRD: `../prd.md`
- Task overview: `../tasks.md`

## Scope
### In scope
- Identify the simplest maintainable place to enable smooth scrolling for the landing page.
- Implement smooth scrolling for in-page anchor navigation targeting both `#about` and `#contact`.
- Keep existing `About` and `Contact` header anchor behavior working.

### Out of scope
- Rewriting page navigation.
- Adding JavaScript-heavy scrolling logic if a simpler style-based approach is enough.
- Changing unrelated global motion behavior.

## Step checklist
- [x] Inspect whether smooth scrolling already exists in styles or scripts.
- [x] Add the smallest maintainable smooth-scroll implementation if missing.
- [x] Confirm the new CTA and existing anchor links still target the correct sections.
- [x] Confirm smooth scrolling applies to both About and Contact in-page navigation.
- [x] Verify reduced-complexity behavior is preserved if JavaScript is unavailable.

## Acceptance criteria
- Activating the new CTA scrolls smoothly to the contact section.
- Navigating to both `#about` and `#contact` on the landing page uses smooth scrolling.
- Existing anchor navigation on the landing page still works.
- The solution is simple, maintainable, and appropriate for the current stack.
- No new route, modal, or separate page is introduced.

## Implementation notes
- Prefer CSS-based smooth scrolling if it fits the current app and does not conflict with existing behavior.
- Reuse existing anchor IDs and current page structure.
- The change should cover both the About and Contact anchor destinations, not only the new CTA.
- Keep the change narrow and easy for a junior developer to trace.

## Completion notes
- Added CSS-based smooth scrolling in `app/src/ui/styles.css` for `html` under `prefers-reduced-motion: no-preference`.
- Updated `app/src/ui/styles.generated.css` to keep the inlined shipped stylesheet aligned in this environment.
- The solution applies to both `#about` and `#contact` anchor navigation, including header links and the new CTA, without requiring JavaScript.
