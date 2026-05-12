---
type: task
feature_id: 006
feature_slug: initial-portfolio-landing-page
task_id: 02
task_slug: implement-the-shared-header-and-anchor-navigation-structure
status: completed
created: 2026-05-12
updated: 2026-05-12
---

# Task 02: Implement the shared header and anchor navigation structure

## Objective
Update the top-level site structure so the app has the correct navigation for the revised single-page portfolio flow.

## Context links
- `../prd.md`
- `../tasks.md`

## Scope
### In scope
- Update the shared header to show `Simonas Narbutas` on the left.
- Add `About`, `Contact`, and `Journal` navigation on the right.
- Keep the theme selector in the right-side navigation group.
- Point `About` to `/#about`.
- Point `Contact` to `/#contact`.
- Preserve existing journal routing behavior.

### Out of scope
- Building the section content itself.
- Building the animation itself.
- Final page styling polish beyond what is needed for working structure.

## Step checklist
- [x] Update the shared header labels and layout.
- [x] Update header active-state behavior for the single-page home and journal.
- [x] Point internal navigation to home-page anchors.
- [x] Keep `/`, `/journal`, and theme behavior working.
- [x] Add or update tests for route and header behavior.

## Acceptance criteria
- The header matches the revised navigation structure.
- `About` and `Contact` point to stable home-page anchors.
- Existing journal routes still work.
- Theme selector behavior still works.

## Implementation notes
- Reuse shared components where practical.
- Keep active-state logic deterministic.
- Avoid unnecessary refactors outside the page shell and routing.

## Completion notes
- Updated the shared header to show `Simonas Narbutas` on the left and `About | Contact | Journal | 🎨` on the right.
- Pointed the internal header links to `/#about` and `/#contact`.
- Kept active-state behavior deterministic by marking `/` as active on the home page and `/journal` as active on journal pages.
- Updated UI and route tests, then verified behavior with `cargo test`.
