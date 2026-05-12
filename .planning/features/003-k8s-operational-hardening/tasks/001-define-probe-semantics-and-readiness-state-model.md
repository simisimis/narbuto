---
type: task
feature_id: 003
feature_slug: k8s-operational-hardening
task_id: 001
task_slug: define-probe-semantics-and-readiness-state-model
status: completed
created: 2026-05-11
updated: 2026-05-12
---

# 001 Task: Define probe semantics and readiness state model

## Objective
Define clear, implementable semantics for liveness/readiness and introduce minimal internal readiness state boundaries needed by the web layer.

## Context links
- `../prd.md`
- `../tasks.md`

## Scope
- In:
  - Decide readiness/liveness criteria for this app
  - Define minimal state representation for readiness
  - Keep design compatible with stale-while-revalidate behavior
- Out:
  - Full endpoint implementation
  - Helm chart wiring

## Step checklist
- [x] Define liveness criteria independent of GitHub availability.
- [x] Define readiness criteria for startup and steady state.
- [x] Decide `/health` compatibility behavior.
- [x] Add minimal readiness state model in app runtime boundaries.

## Acceptance criteria
- Probe semantics are explicit and documented in code-level comments/notes.
- Readiness state model is simple, testable, and does not require DB persistence.
- Decisions are ready to be consumed by endpoint implementation task.

## Implementation notes
- Keep semantics operator-friendly and non-flappy.
- Prefer conservative readiness behavior over aggressive churn.

## Completion notes
- Added `app/src/web/probes.rs` with `ProbeState` and `ReadinessState`.
- Semantics documented in code comments: liveness is process-local; readiness starts as `Starting` and turns `Ready` after first successful sync; background refresh failures keep readiness stable for stale-cache serving.
- `/health` compatibility decision documented in `app/src/web/mod.rs`: keep liveness-oriented OK behavior for backward compatibility.
- Wired runtime boundaries in `app/src/lib.rs` and `app/src/content/refresh.rs` so startup/background refresh transition readiness to `Ready` on success.
