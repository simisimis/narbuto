---
type: task
feature_id: 003
feature_slug: k8s-operational-hardening
task_id: 003
task_slug: harden-helm-probe-and-refresh-tuning-configuration
status: completed
created: 2026-05-11
updated: 2026-05-12
---

# 003 Task: Harden Helm probe and refresh tuning configuration

## Objective
Expose and align Kubernetes probe and refresh tuning values in Helm with safe operational defaults.

## Context links
- `../prd.md`
- `../tasks.md`

## Scope
- In:
  - Add/adjust probe config knobs in `values.yaml` + templates
  - Ensure refresh interval/timeout/retry tunables are exposed and documented
  - Align env/config contracts with app expectations
- Out:
  - Broad infra redesign

## Step checklist
- [x] Add probe path/timing/threshold values for readiness/liveness.
- [x] Wire template rendering for all configured probe fields.
- [x] Validate refresh tuning env wiring remains correct.
- [x] Choose conservative defaults that avoid restart loops.

## Acceptance criteria
- Helm chart renders probes and refresh envs from values correctly.
- Defaults are operationally safe for cold start and transient upstream failures.
- App config and Helm env names stay aligned.

## Implementation notes
- Keep values explicit and avoid hidden coupling.
- Validate with `helm template`/`helm lint` in later validation task.

## Completion notes
- Updated Helm probe defaults in `infra/helm/narbuto/values.yaml` to use `/readyz` and `/livez` with explicit timing/threshold fields.
- Wired all readiness/liveness fields in `infra/helm/narbuto/templates/deployment.yaml`: `path`, `initialDelaySeconds`, `periodSeconds`, `timeoutSeconds`, `failureThreshold`, `successThreshold`.
- Kept refresh tunables explicit (`refreshIntervalSeconds`, `refreshTimeoutSeconds`, `refreshRetryLimit`) and documented their mapping to `REFRESH_*` env vars expected by `app/src/config.rs`.
- Verified rendering and linting: `helm template narbuto infra/helm/narbuto` and `helm lint infra/helm/narbuto`.
