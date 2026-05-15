---
type: task
feature_id: 009
feature_slug: journal-source-copy-and-footer-credit-policy
task_id: "01"
task_slug: replace-journal-copy-and-add-source-link
status: completed
created: 2026-05-15
updated: 2026-05-15
---

# Task 01: Replace journal section copy and add source repo link

## Objective
Replace the existing build-log wording with "My after school journeys" messaging and add a user-visible link to the source GitHub repository used for journal fetches.

## Context Links
- PRD: `../prd.md`
- Task overview: `../tasks.md`

## Scope
### In scope
- Locate the section currently showing "Build logs pulled from GitHub" text.
- Replace section title/body copy for the new message.
- Add a clickable repo link near the updated copy.
- Reuse existing repository URL source/logic already used by journal fetching.

### Out of scope
- Changing journal data fetching behavior.
- Adding new config/env variables.
- Redesigning unrelated page sections.

## Steps
- [x] Locate the component/template where the old copy is rendered.
- [x] Replace the full section content per PRD intent.
- [x] Build repository link from existing repo URL source.
- [x] Ensure link renders correctly in SSR output.
- [x] Add brief implementation note where repo URL reuse is done.

## Acceptance Criteria
- Old string "Build logs pulled from GitHub" is removed from UI output.
- New section messaging includes "My after school journeys".
- A visible clickable link opens the correct source repository.
- No second hardcoded repo source is introduced.

## Implementation Notes
- Prefer reusing an existing helper/value that the journal fetch path already uses.
- Keep copy constants close to the rendering component for easy future edits.

## Completion Notes
- Replaced journal hero copy with "My after school journeys" and source repo link.
- Passed configured repository from app runtime config through web state into journal page rendering.
- Added code comment documenting reuse of sync repository value.
- Verified with focused tests:
  - `cargo test --test journal_filtering --test probe_contract --quiet`
  - `cargo test ui::tests::journal_pages_mark_journal_as_active --quiet`
