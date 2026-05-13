---
type: task
feature_id: 007
feature_slug: update-about-copy-and-contact-cta
task_id: 03
task_slug: add-regression-coverage-for-about-cta
status: completed
created: 2026-05-13
updated: 2026-05-13
---

# Task 03: Add regression coverage for the landing-page CTA update

## Objective
Add or update the smallest useful automated checks so the About copy update and contact CTA behavior stay covered by tests or render assertions.

## Context links
- PRD: `../prd.md`
- Task overview: `../tasks.md`

## Scope
### In scope
- Inspect existing landing-page tests or SSR render assertions.
- Add or update assertions for the new About copy.
- Add or update assertions for the CTA link target.
- Confirm the relevant verification command passes.

### Out of scope
- Broad test refactors.
- End-to-end browser automation unless it already exists and is the smallest option.
- Unrelated coverage improvements.

## Step checklist
- [x] Locate the current landing-page test or render coverage.
- [x] Add assertions for the exact About copy.
- [x] Add assertions for the new CTA presence and destination.
- [x] Run the smallest meaningful verification command.
- [x] Record the verification result in completion notes.

## Acceptance criteria
- Automated coverage verifies the new About copy is rendered.
- Automated coverage verifies the CTA exists and targets the contact section.
- The selected verification command passes.
- No unrelated tests are changed without need.

## Implementation notes
- Prefer extending existing SSR output assertions if they already cover landing-page anchors.
- Keep assertions explicit and easy to understand.
- Use the smallest meaningful test command for the affected code.

## Completion notes
- Extended the landing-page SSR assertions in `app/src/ui/mod.rs` to cover the exact About copy, the CTA markup targeting `/#contact`, and the presence of smooth-scrolling CSS.
- Verification: `cd app && cargo test ui::tests` ✅
