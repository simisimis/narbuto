---
type: task
feature_id: 007
feature_slug: update-about-copy-and-contact-cta
task_id: 01
task_slug: update-about-copy-and-cta-markup
status: completed
created: 2026-05-13
updated: 2026-05-13
---

# Task 01: Update the about section copy and CTA markup

## Objective
Replace the existing placeholder paragraph in the landing page About section with the provided final copy and add a button below it that points to the existing `#contact` section.

## Context links
- PRD: `../prd.md`
- Task overview: `../tasks.md`

## Scope
### In scope
- Find the existing About section content in the landing page.
- Replace the placeholder paragraph text with the provided final copy.
- Add a CTA button below the paragraph in the same content block.
- Point the button to `/#contact` or `#contact`, following the existing landing-page anchor-link convention used in the app.
- Keep the current layout and design structure intact.

### Out of scope
- Implementing smooth-scroll behavior itself if extra code or styles are needed.
- Changing the contact section content.
- Redesigning the about card.
- Changing other landing-page sections.

## Step checklist
- [x] Inspect the current landing-page About section implementation.
- [x] Replace the placeholder text with the exact approved copy from the PRD.
- [x] Add the CTA button below the paragraph.
- [x] Reuse existing button styling patterns where possible.
- [x] Verify the landing page still renders with the updated About content.

## Acceptance criteria
- The old placeholder About text is removed.
- The About section displays this exact text:
  - `At home and at work, I build infrastructure, observability, and CI/CD systems across cloud and bare-metal environments.`
- A CTA button appears below the paragraph in the About section.
- The CTA points to the existing contact section anchor.
- The visual structure of the About section remains otherwise unchanged.

## Implementation notes
- Default CTA label: `Contact` unless the user clarifies a different label during implementation.
- Prefer the smallest change in the landing-page page/component code.
- Match the existing style system instead of introducing a new custom pattern.

## Completion notes
- Replaced the About placeholder paragraph in `app/src/ui/pages.rs` with the exact approved copy.
- Added a `Contact` CTA below the paragraph using the existing button styling pattern and linking to `/#contact`.
- Verified the updated landing page render with `cargo test ui::tests`.
