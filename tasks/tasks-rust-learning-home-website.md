## Relevant Files

- `apps/web/src/main.rs` - Axum startup and router composition root.
- `crates/ui/` - Dioxus landing/blog UI components and theme behavior.
- `crates/content/` - GitHub Markdown fetch/parse/cache pipeline.
- `crates/domain/` - Post metadata model and validation rules.
- `crates/web-core/` - Request handlers, services, and app-level error handling.
- `tests/` - Cross-crate integration tests for content and routing behavior.
- `flake.nix` - Fenix-based dev and build configuration with package/image outputs.
- `Dockerfile` - Container build definition (to align with layered image workflow).
- `helm/narbuto/` - Helm values/templates for deployment configuration.
- `docs/` - Implementation docs, runbooks, and content contract.

### Notes

- Unit tests should live close to crate modules; cross-crate behavior tests should live in `tests/`.
- Use `cargo test` for full test runs and `cargo test -p <crate-name>` for targeted checks.
- Validate flake outputs and environment via `nix` commands when build/deployment tasks are implemented.

## Instructions for Completing Tasks

**IMPORTANT:** As each sub-task is completed, update this file by changing `- [ ]` to `- [x]` immediately.

## Tasks

- [x] 0.0 Create feature change (jj)
  - [x] 0.1 Create a new jj change for this feature (example: `jj new -m "feat: rust learning home website"`)
  - [x] 0.2 Capture scope links in change description (`tasks/prd-rust-learning-home-website.md`, `tasks/arch-rust-workspace-layout.md`)
- [ ] 1.0 Bootstrap Rust workspace and project skeleton aligned with architecture
  - [ ] 1.1 Create workspace root `Cargo.toml` and register member crates/apps
  - [ ] 1.2 Create initial directory layout: `apps/web`, `crates/{ui,content,domain,web-core}`, `tests`, `docs`, `helm/narbuto`
  - [ ] 1.3 Add minimal crate manifests and starter module structure for each workspace member
  - [ ] 1.4 Wire `apps/web` dependencies to internal crates per architecture dependency direction
- [ ] 2.0 Implement core web application (Axum + Dioxus) with landing and blog pages
  - [ ] 2.1 Implement Axum server bootstrap and router setup in `apps/web/src/main.rs`
  - [ ] 2.2 Implement landing page UI with portfolio-focused sections and responsive layout
  - [ ] 2.3 Implement blog list page and single-post page shell in Dioxus
  - [ ] 2.4 Add health endpoints for readiness/liveness probes
- [ ] 3.0 Implement GitHub Markdown ingestion, parsing, caching, and refresh behavior
  - [ ] 3.1 Define content source configuration (repo/branch/path/raw HTTPS base)
  - [ ] 3.2 Implement raw HTTPS fetcher for markdown files from public GitHub content
  - [ ] 3.3 Implement front matter + markdown parser and conversion pipeline
  - [ ] 3.4 Implement cache store with startup sync and stale-while-revalidate reads
  - [ ] 3.5 Implement periodic background refresh with configurable interval/timeout/retry/jitter
- [ ] 4.0 Add filtering, theming, validation, and resilience requirements from PRD
  - [ ] 4.1 Enforce required metadata validation (`title`, `date`, `tags`, `slug`, `summary`)
  - [ ] 4.2 Implement tag/topic filtering on blog list (`nix`, `k8s`, `iot`, etc.)
  - [ ] 4.3 Implement light/dark theme toggle and persisted preference in browser storage
  - [ ] 4.4 Implement graceful fallback behavior when refresh/fetch fails (serve last known good content)
  - [ ] 4.5 Decide and implement invalid front matter handling policy (deferred PRD open question)
- [ ] 5.0 Add tests and documentation for developer and operator workflows
  - [ ] 5.1 Add unit tests for domain validation and parsing rules
  - [ ] 5.2 Add unit tests for content fetch/cache/refresh logic
  - [ ] 5.3 Add integration tests in `tests/` for routes, post rendering, and filtering behavior
  - [ ] 5.4 Add docs for local development, content repo contract, and runbook basics in `docs/`
  - [ ] 5.5 Add docs for theme behavior, failure modes, and operational troubleshooting
- [ ] 6.0 Implement build and deployment artifacts (flake package, layered image, Docker, Helm)
  - [ ] 6.1 Implement root `flake.nix` using `github:nix-community/fenix` for dev and build toolchains
  - [ ] 6.2 Expose flake output for Rust package build
  - [ ] 6.3 Expose flake output for layered Docker image build
  - [ ] 6.4 Update/replace `Dockerfile` to match Rust app runtime needs
  - [ ] 6.5 Create/update Helm chart templates/values for image, env config, probes, and content refresh settings
- [ ] 7.0 Validate end-to-end behavior against PRD success metrics
  - [ ] 7.1 Validate app behavior locally: landing page, blog listing/detail, filtering, theme persistence
  - [ ] 7.2 Validate resilience behavior with simulated GitHub fetch failures and cache fallback
  - [ ] 7.3 Validate `flake.nix` evaluation and both outputs (package + layered image)
  - [ ] 7.4 Validate container run behavior and Helm chart configuration consistency
  - [ ] 7.5 Cross-check implementation against PRD success metrics and document gaps/follow-ups
