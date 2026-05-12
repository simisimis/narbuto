---
type: prd
feature_id: 003
feature_slug: k8s-operational-hardening
status: completed
created: 2026-05-11
updated: 2026-05-12
---

# Product Requirements Document (PRD): Kubernetes Operational Hardening

## 1. Introduction / Overview
This feature hardens Narbuto for reliable Kubernetes operation after the core app and UI migration are complete. It focuses on probe semantics, refresh tuning, Helm defaults, and deployment/rollback confidence.

## 2. Goals
- Improve production reliability in Kubernetes.
- Make readiness/liveness behavior explicit and operationally meaningful.
- Finalize Helm-level runtime tuning for content refresh and probes.
- Provide clear runbook guidance for deploy, validate, and rollback.

## 3. User Stories
- As an operator, I want probes that represent real app health so rollouts are safe.
- As an operator, I want configurable refresh/probe tuning so I can adapt to cluster conditions.
- As an operator, I want a clear validation and rollback flow so incidents are recoverable quickly.

## 4. Functional Requirements
1. The app must expose explicit liveness and readiness HTTP endpoints suitable for Kubernetes probes.
2. Liveness endpoint must indicate process/service liveliness independent of external GitHub availability.
3. Readiness endpoint must indicate whether the app is ready to serve traffic according to defined startup/readiness rules.
4. Existing `/health` behavior must remain backward-compatible or be clearly deprecated with migration guidance.
5. Helm chart must support configuring probe paths and timings (initial delay, period, timeout, failure/success thresholds).
6. Helm chart must expose refresh tuning values (interval, timeout, retry limit, jitter behavior where applicable).
7. Defaults must favor safe rollout behavior and avoid aggressive restart loops.
8. App logs must include enough structured context to diagnose readiness/refresh/probe failures.
9. Operations docs must include probe expectations, common failure modes, and rollback steps.

## 5. Technical Requirements
- Add readiness/liveness handlers in `app/src/web/` and wire into router.
- Introduce or reuse internal state needed to represent readiness (without adding a database).
- Keep stale-while-revalidate behavior intact.
- Update Helm templates/values to wire probe endpoints and tunables.
- Ensure env/config contracts stay aligned across app config, flake image env, and Helm values.
- Add or update integration tests for probe endpoint behavior.

## 6. Non-Goals (Out of Scope)
- Multi-region/high-availability redesign.
- New content source backends.
- Authentication/authorization changes.
- Full observability platform buildout.

## 7. Design Considerations
- Keep probe semantics simple and predictable for operators.
- Prefer conservative defaults over aggressive fail-fast behavior.
- Maintain compatibility with current homelab deployment model.

## 8. Technical Considerations
- Readiness should avoid flapping during transient GitHub failures when stale cache is still serviceable.
- Liveness should not depend on external network calls.
- Probe thresholds should account for cold startup and content sync latency.
- Changes should remain deterministic and testable in local/container validation.

## 9. Success Metrics
- Kubernetes probes pass under normal operation with stable pod lifecycle behavior.
- No unnecessary restarts during temporary GitHub/content source outages.
- Helm chart exposes and applies documented tuning values.
- Validation commands/tests for probe behavior pass in CI/local checks.
- Runbook enables operator to diagnose and recover from common failures quickly.

## 10. Open Questions
- Resolved: readiness gates traffic until at least one successful content sync has completed in the current process lifetime.
- Resolved: after becoming ready, transient refresh failures do not drop readiness back to starting while stale cached content remains serviceable.
- Resolved: `/health` remains a backward-compatible liveness-oriented endpoint and returns the same response as `/livez`.
- Resolved default Helm timings:
  - readiness: `initialDelaySeconds=5`, `periodSeconds=10`, `timeoutSeconds=2`, `failureThreshold=6`, `successThreshold=1`
  - liveness: `initialDelaySeconds=30`, `periodSeconds=20`, `timeoutSeconds=2`, `failureThreshold=3`, `successThreshold=1`
