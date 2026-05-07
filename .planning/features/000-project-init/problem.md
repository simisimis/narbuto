---
type: problem
feature_id: 000
feature_slug: project-init
status: completed
created: 2026-05-07
updated: 2026-05-07
---

# 00 Problem: Rust Learning Home Website

## Question / Context
- Build and ship a Rust-only personal website MVP that replaces the old static site and supports portfolio + journey/blog content sourced from a separate public GitHub repo.
- Keep implementation operationally simple for homelab Kubernetes deployment (Helm, no DB/auth/comments).
- Source requirements from:
  - `prd.md`
  - `architecture.md`

## Proposed Solution
- Implement a single deployable Rust app under `app/` using Axum + Dioxus.
- Ingest markdown posts from GitHub raw content endpoints with cache + periodic refresh using stale-while-revalidate.
- Build/package via root `flake.nix` (fenix toolchain), ship layered image, and deploy with Helm chart in `infra/helm/narbuto/`.

## Tasks
- `00.01` `tasks/00.01-bootstrap-rust-app-skeleton.md` — create app/module/repo baseline.
- `00.02` `tasks/00.02-implement-nix-build-and-deployment-artifacts.md` — deliver flake + image + Helm baseline.
- `00.03` `tasks/00.03-establish-runtime-scaffolding.md` — complete config/CLI/logging/server/metrics/error boundaries.
- `00.04` `tasks/00.04-implement-core-website-experience.md` — implement landing/blog UI and route wiring.
- `00.05` `tasks/00.05-implement-github-content-ingestion-and-refresh.md` — implement fetch/parse/cache/refresh pipeline.
- `00.06` `tasks/00.06-add-filtering-theming-validation-and-resilience.md` — implement UX + validation + resilience behaviors.
- `00.07` `tasks/00.07-add-tests-and-operations-documentation.md` — add tests and operator/developer docs.
- `00.08` `tasks/00.08-validate-end-to-end-against-prd-metrics.md` — validate behavior against PRD success metrics.

## Constraints / Dependencies
- Rust-only implementation; avoid other language stacks.
- Keep Rust package metadata/source under `app/`; avoid extra crates unless boundaries harden.
- Runtime config precedence: `CLI > ENV > config.toml > defaults`.
- Health/metrics endpoints required for Kubernetes probes and monitoring.
- Nix/Helm runtime contracts must remain aligned (port/env/refresh settings).

## Decisions
- App layout: self-contained in `app/` with internal modules (`config`, `domain`, `content`, `web`, `ui`).
- `main.rs` stays thin; business logic lives in library modules.
- Monitoring endpoints in MVP: `/health` and `/metrics`.
- Baseline deps chosen: `clap`, `axum`, `axum-prometheus`, `serde`, `toml`, `tracing`, `tracing-subscriber`, `thiserror`, `anyhow`.
- Flake inputs/toolchain baseline: `nixpkgs`, `flake-utils`, `fenix`; include layered image output.

## Status
- completed