---
type: prd
feature_id: 000
feature_slug: project-init
status: completed
created: 2026-05-07
updated: 2026-05-07
---

# Product Requirements Document (PRD): Rust Learning Home Website

Related architecture document: `architecture.md`.

## 1. Introduction / Overview
Build a new personal website in Rust using Axum and Dioxus to replace the old static site in `src/`.
The primary purpose is a visit card/portfolio with information about Simonas, and the secondary purpose is a journey log page that displays Markdown posts from a separate public GitHub repository.

The project is also a practical home-lab learning exercise for modern Rust web libraries and containerized deployment to Kubernetes with Helm.

## 2. Goals
- Deliver a Rust-only web app (Axum + Dioxus) deployable as a container image on homelab Kubernetes with Helm.
- Include a root-level `flake.nix` for reproducible development and build outputs.
- Expose Nix flake outputs for both the Rust package and a layered container image.
- Provide a modern landing page presenting profile, links, and current focus.
- Provide a journey/blog page that reads and displays Markdown posts from a separate public GitHub repo.
- Support quick filtering on tags/topics (including `nix`, `k8s`, `iot`).
- Include a light/dark theme toggle.
- Keep MVP operationally simple (no DB, no auth, no comments).

## 3. User Stories
- As a visitor, I want to quickly understand who Simonas is and what he is working on.
- As a visitor, I want to browse journey posts and filter them by topics like nix, k8s, and iot.
- As the site owner, I want to publish posts by pushing Markdown files to a public GitHub repo without changing app code.
- As the site owner, I want the site to stay usable in Kubernetes even if GitHub is temporarily unavailable.
- As the site owner, I want the project to improve my practical Rust ecosystem skills.

## 4. Functional Requirements
1. The system must provide a landing page with an intro/profile section, useful links, and current focus summary.
2. The system must provide a journey/blog listing page sourced from a separate public GitHub repository.
3. The system must render Markdown post content to HTML safely for display.
4. The system must parse required post metadata used by the UI (title, date, tags, slug, summary).
5. The system must allow filtering posts by tags/topics on the blog listing page.
6. The system must provide a single-post detail view.
7. The system must support a light/dark theme toggle and persist theme preference in browser storage.
8. The system must fetch and cache external post content without requiring a database.
9. The system must perform startup sync plus fixed-interval background refresh using stale-while-revalidate behavior.
10. The system must degrade gracefully when GitHub is unavailable by serving last known good content when possible.
11. The system must expose health endpoints suitable for Kubernetes readiness/liveness probes.
12. The system must be containerized as a Docker/OCI-compatible image and configurable through Helm values (image, env, probes, resources).
13. The project root must include a `flake.nix` file using `github:nix-community/fenix` toolchains for development and builds.
14. Flake outputs must include both a buildable Rust package and a layered container image artifact.
15. Posts must include a valid date field; posts missing date are invalid content.
16. Refresh tuning values (interval/timeout/retries) must be configurable and can be finalized during Helm chart hardening.
17. The implementation must use Rust only; do not introduce other language stacks.

## 5. Non-Goals (Out of Scope)
- User authentication and authorization.
- Commenting system.
- Admin CMS/editor interface.
- Database-backed persistence in MVP.
- Full-text search beyond tag/topic filtering.
- Multi-language (i18n).

## 6. Design Considerations
- Use modern, reusable Dioxus component patterns across pages.
- Landing page should feel intentional and portfolio-first, not generic boilerplate.
- Blog list should prioritize readability and quick filtering.
- Theme toggle should be visible and reliable across desktop and mobile.
- Responsive behavior for desktop and mobile is required.

## 7. Technical Considerations
- App stack: Axum (server/routing) + Dioxus (UI/components).
- Nix integration: project must define `flake.nix` with explicit outputs for app package and layered container image.
- Nix toolchain source: use `github:nix-community/fenix` for Rust toolchain in both dev shell and build pipeline.
- Content source: separate public GitHub repository with Markdown files.
- This section defines constraints and expected behavior only; crate boundaries and repository layout live in `architecture.md`.
- Recommended content ingestion for MVP:
  - startup fetch on application boot
  - fixed-interval background refresh from public HTTPS raw content endpoints
  - per-refresh timeout and bounded retries (values can be finalized during Helm work)
  - jittered interval to avoid synchronized request spikes after pod restarts
  - parse Markdown + front matter metadata
  - cache parsed results in memory or local file cache
  - stale-while-revalidate serving strategy (keep site readable during fetch errors)
- Recommended post front matter schema:

```md
---
title: "Post title"
date: "2026-04-18"
tags: ["nix", "k8s"]
slug: "post-title"
summary: "One to two sentence preview"
---
```

- Deployment:
  - Nix flake output for layered container image build artifact
  - Helm chart values for GitHub source repo/branch/path, refresh interval, timeout/retry controls, and cache behavior

- Operational concerns:
  - raw-content endpoint availability and rate limiting
  - fallback behavior when fetch operations fail
  - structured logs for content fetch/parse failures

## 8. Success Metrics
- App deploys successfully on homelab Kubernetes and remains healthy under probes.
- `flake.nix` exists and evaluates successfully.
- Flake produces both expected outputs: Rust package and layered container image.
- Landing page and journey pages load correctly on desktop and mobile.
- New Markdown posts in the public content repo appear on the site within configured refresh window, without rebuilding the image.
- Visitors can filter posts by tags such as nix, k8s, and iot.
- Theme preference persists across page reloads and revisits.
- No critical runtime errors during a 7-day post-deploy observation period.

## 9. Open Questions
- For invalid front matter handling, should MVP skip silently or log warnings while skipping? (Decision deferred.)
