---
type: task
task_id: 04
feature_id: 010
feature_slug: gha-ci-dockerhub-publish-on-merge
status: completed
created: 2026-05-15
updated: 2026-05-15
---

# Task 04: Add workflow guardrails and verification notes

## Objective
Finalize workflow quality by adding guardrails and brief repo-level notes for maintainers.

## Context links
- `../prd.md`
- `../tasks.md`

## Scope
### In scope
- Confirm minimal workflow permissions.
- Add clear comments or docs for required secrets and image naming values.
- Add quick verification guidance for maintainers.

### Out of scope
- New deployment automation.

## Step checklist
- [x] Review workflow permissions and reduce where possible.
- [x] Add notes for required secrets (`DOCKERHUB_USERNAME`, `DOCKERHUB_TOKEN`).
- [x] Add note for setting Docker namespace/repo values.
- [x] Add short validation checklist (trigger, CI pass, publish behavior).

## Acceptance criteria
- Maintainer-facing notes exist for setup and verification.
- Workflow configuration is understandable and minimally privileged.

## Implementation notes
- Keep notes short and actionable for junior developers.
- Prefer repo docs or workflow comments already used in project.

## Completion notes
- Confirmed workflow uses minimal permissions: `contents: read` only.
- Added inline workflow comments clarifying secret usage and repo naming behavior.
- Added maintainer-facing setup and verification guidance in `docs/operations-runbook.md` for Docker Hub secrets, naming, published tags, and runbook checks.
- Documented that `latest` is mutable and updated with normal `docker push` (no force push needed).
