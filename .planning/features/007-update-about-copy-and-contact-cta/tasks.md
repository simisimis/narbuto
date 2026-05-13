---
type: task-overview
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

# Task Overview: Update About Copy and Add Contact CTA

## Summary
Implement a small landing-page update that replaces the current About placeholder copy, adds a contact call-to-action below it, and preserves the existing landing-page design while enabling smooth scrolling to the contact section.

## Task Table
| ID | Status | Title | File |
| --- | --- | --- | --- |
| 01 | completed | Update the about section copy and CTA markup | `tasks/01-update-about-copy-and-cta-markup.md` |
| 02 | completed | Enable smooth scrolling for in-page CTA navigation | `tasks/02-enable-smooth-scroll-for-contact-cta.md` |
| 03 | completed | Add regression coverage for the landing-page CTA update | `tasks/03-add-regression-coverage-for-about-cta.md` |

## Current active task
- None. All planned tasks are completed.

## Context loading rules
When working a task for this feature, load only:
- `./prd.md`
- `./tasks.md`
- the single active task file being executed

Inspect code and manifests only as needed to complete that task.

## Release and completion notes
- Change type: `feature`
- Required version bump when the final task is completed: `minor`
- Likely version targets:
  - `app/Cargo.toml`
  - `app/package.json`
- When the last planned task is completed, `work-task` should:
  - mark this file as `completed`
  - mark `prd.md` as `completed`
  - perform the required version bump on the related manifests
