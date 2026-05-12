---
type: task
feature_id: 003
feature_slug: k8s-operational-hardening
task_id: 005
task_slug: update-operations-docs-and-run-final-hardening-validation
status: completed
created: 2026-05-11
updated: 2026-05-12
---

# 005 Task: Update operations docs and run final hardening validation

## Objective
Finalize operator guidance and verify end-to-end hardening behavior before marking feature complete.

## Context links
- `../prd.md`
- `../tasks.md`

## Scope
- In:
  - Update runbook/observability docs for new probe endpoints and tuning
  - Validate app + Helm behavior via commands
  - Capture any residual operational risks
- Out:
  - Non-operational product feature work

## Step checklist
- [x] Update docs for probe semantics and troubleshooting.
- [x] Update docs for Helm tuning values and recommendations.
- [x] Run validation checks (`cargo test`, `cargo clippy`, `helm lint`, `helm template`).
- [x] Summarize final readiness and rollback guidance.

## Acceptance criteria
- Operator docs reflect implemented behavior and knobs.
- Validation commands pass and are recorded.
- Feature can be marked complete with clear operational confidence.

## Implementation notes
- Keep guidance concise and action-oriented.
- Include rollback-safe defaults and quick diagnosis steps.

## Completion notes
- Updated `docs/operations-runbook.md` with probe endpoint semantics for `/livez`, `/readyz`, and `/health`, Helm tuning defaults, troubleshooting guidance, and rollback-safe recommendations.
- Updated `docs/observability.md` with probe diagnostics and quick interpretation patterns for rollout triage.
- Validation checks passed:
  - `cd app && cargo test`
  - `cd app && cargo clippy --all-targets --all-features -- -D warnings`
  - `helm lint infra/helm/narbuto`
  - `helm template narbuto infra/helm/narbuto`
- Residual risk: readiness remains dependent on first successful sync per process lifetime; prolonged upstream outage after pod restart can delay readiness until source recovers.
