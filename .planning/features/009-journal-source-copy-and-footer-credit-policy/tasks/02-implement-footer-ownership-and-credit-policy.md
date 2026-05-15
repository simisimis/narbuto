---
type: task
feature_id: 009
feature_slug: journal-source-copy-and-footer-credit-policy
task_id: "02"
task_slug: implement-footer-ownership-and-credit-policy
status: completed
created: 2026-05-15
updated: 2026-05-15
---

# Task 02: Implement footer ownership text and credit policy

## Objective
Add footer ownership text and implement the policy: include Dioxus/Tailwind/DaisyUI credits only when required by license/compliance.

## Context Links
- PRD: `../prd.md`
- Task overview: `../tasks.md`

## Scope
### In scope
- Add/verify ownership text equivalent to `© Simonas Narbutas 2026`.
- Decide footer credit rendering behavior based on license requirement check.
- Document the decision where footer copy is defined (comment or doc note).

### Out of scope
- Full legal review of all dependencies.
- Footer redesign unrelated to this copy change.

## Steps
- [x] Locate footer rendering code.
- [x] Add ownership text with correct year/name format.
- [x] Verify whether Dioxus/Tailwind/DaisyUI attribution is required for this app context.
- [x] Implement footer credit output based on requirement outcome.
- [x] Document the decision near the code path.

## Acceptance Criteria
- Footer displays ownership text.
- Extra framework/library credits are shown only if required.
- Credit decision is documented at the copy source.

## Implementation Notes
- Keep footer concise by default.
- If credits are optional, avoid adding visual noise.

## Completion Notes
- Added a global footer in `render_document` with ownership text: `© Simonas Narbutas 2026`.
- Implemented credit policy flag and defaulted it to minimal footer output.
- Documented policy in code comments near footer constants:
  - credits are hidden by default;
  - can be enabled only if required by compliance decisions.
- Verified via targeted tests:
  - `cargo test ui::tests::landing_page_marks_home_as_active_and_shows_anchor_links --quiet`
  - `cargo test --test journal_filtering --quiet`
