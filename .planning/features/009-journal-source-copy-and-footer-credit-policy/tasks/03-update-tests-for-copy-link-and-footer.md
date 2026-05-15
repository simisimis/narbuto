---
type: task
feature_id: 009
feature_slug: journal-source-copy-and-footer-credit-policy
task_id: "03"
task_slug: update-tests-for-copy-link-and-footer
status: completed
created: 2026-05-15
updated: 2026-05-15
---

# Task 03: Update tests for copy, source link, and footer text

## Objective
Update existing tests (and add focused tests if missing) so new copy, repo link behavior, and footer text policy are validated.

## Context Links
- PRD: `../prd.md`
- Task overview: `../tasks.md`

## Scope
### In scope
- Update tests that assert old "Build logs pulled from GitHub" text.
- Add/adjust assertions for "My after school journeys".
- Add/adjust assertions for source repo link rendering.
- Add/adjust assertions for footer ownership text and credit behavior.

### Out of scope
- Broad refactor of test suite unrelated to this feature.

## Steps
- [x] Search for tests referencing old copy.
- [x] Update expectations to new copy/link/footer behavior.
- [x] Add small focused test coverage if missing.
- [x] Run relevant app tests and capture results.

## Acceptance Criteria
- Any tests tied to old string are updated.
- New behavior is covered by passing tests.
- Test run for affected scope passes locally.

## Implementation Notes
- Keep tests narrow and readable.
- Prefer stable assertions over fragile snapshot-only changes.

## Completion Notes
- Added focused journal-page assertions for:
  - `My after school journeys`
  - source repo link (`https://github.com/simisimis/project-blog`)
  - footer ownership text
  - default hidden framework credits
  - absence of old build-log wording
- Added footer alignment assertion (`text-center`) in UI landing-page test.
- Verification commands:
  - `cargo test --test journal_filtering --test probe_contract --quiet`
  - `cargo test ui::tests::landing_page_marks_home_as_active_and_shows_anchor_links --quiet`
