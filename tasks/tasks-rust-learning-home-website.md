## Relevant Files

- `app/Cargo.toml` - Primary Rust package manifest for the website.
- `app/Cargo.lock` - Rust dependency lockfile for the website package.
- `app/src/main.rs` - Thin startup entrypoint for config, wiring, and server lifecycle.
- `app/src/lib.rs` - Application assembly and module exports.
- `app/src/config.rs` - Runtime config for app behavior and GitHub content settings.
- `app/src/domain/` - Post metadata model, validation, and filter-related domain logic.
- `app/src/content/` - GitHub Markdown fetch/parse/cache/refresh pipeline.
- `app/src/web/` - Axum router, handlers, services, and health endpoints.
- `app/src/ui/` - Dioxus landing/blog UI components and theme behavior.
- `app/tests/` - Integration tests for routes, rendering, filtering, and resilience behavior.
- `flake.nix` - Root Nix flake for dev shell, Rust package build, and layered container image outputs.
- `infra/helm/narbuto/` - Helm values/templates for deployment configuration.
- `docs/` - Implementation docs, runbooks, and content contract.

### Notes

- Keep all Rust package metadata and source inside `app/`.
- Start with one application package and internal modules; do not split into extra crates unless a real boundary emerges.
- Unit tests should live close to modules inside `app/src/`; integration tests should live in `app/tests/`.
- Run Rust commands from `app/`, or use `cargo --manifest-path app/Cargo.toml ...` from the repo root.
- Validate Nix work with `nix flake show`, `nix develop`, and `nix build` once flake tasks are implemented.
- Keep flake image outputs and Helm configuration aligned with the same runtime env/config contract used by the Rust app.

### Task 1 decisions (application structure baseline)

- Put the deployable website app in `app/`.
- Keep all Cargo metadata inside `app/` (`Cargo.toml`, `Cargo.lock`).
- Keep `main.rs` thin and push logic into internal modules under `app/src/`.
- Organize the code into internal modules:
  - `config`
  - `domain`
  - `content`
  - `web`
  - `ui`
- Put integration tests in `app/tests/`.
- Defer extracting separate crates unless reuse, dependency isolation, or compile-time pain clearly justifies it.

### Task 6 decisions (flake + deployment baseline)

- Use flake inputs:
  - `nixpkgs` on `nixos-unstable`
  - `flake-utils`
  - `fenix`, with `fenix.inputs.nixpkgs.follows = "nixpkgs"`
- Use `fenix.overlays.default` and a shared stable Rust toolchain with components:
  - `cargo`
  - `clippy`
  - `rust-src`
  - `rustc`
  - `rustfmt`
  - `rust-analyzer`
  - `llvm-tools-preview`
- Flake should build the Rust package from `app/`.
- Default dev shell should include:
  - `rustToolchain`
  - `just`
  - `jq`
  - `git`
  - `jujutsu`
  - `pkg-config`
  - `openssl`
- Flake outputs for this repo must include:
  - a buildable website package
  - a layered container image artifact for deployment/publishing
- Put deployment chart assets under `infra/helm/`.
- Keep GitHub content source settings and refresh tuning configurable via app config/Helm values rather than hardcoding them in the image.

## Instructions for Completing Tasks

**IMPORTANT:** As each sub-task is completed, update this file by changing `- [ ]` to `- [x]` immediately.

## Tasks

- [x] 0.0 Create feature change (jj)
  - [x] 0.1 Create a new jj change for this feature (example: `jj new -m "feat: rust learning home website"`)
  - [x] 0.2 Capture scope links in change description (`tasks/prd-rust-learning-home-website.md`, `tasks/arch-rust-workspace-layout.md`)
- [x] 1.0 Bootstrap self-contained Rust application skeleton
  - [x] 1.1 Create `app/Cargo.toml` and `app/Cargo.lock`
  - [x] 1.2 Create initial directory layout: `app/src`, `app/tests`, `docs`, `infra/helm/narbuto`
  - [x] 1.3 Add `app/src/lib.rs` and thin `app/src/main.rs`
  - [x] 1.4 Add starter module structure for `config`, `domain`, `content`, `web`, and `ui`
  - [x] 1.5 Keep boundaries as internal modules first; do not introduce extra crates unless needed
- [ ] 2.0 Implement the core web application (Axum + Dioxus) with landing and blog pages
  - [ ] 2.1 Implement server bootstrap and lifecycle in `app/src/main.rs`
  - [ ] 2.2 Implement router/handler composition in `app/src/web/`
  - [ ] 2.3 Implement landing page UI with portfolio-focused sections and responsive layout in `app/src/ui/`
  - [ ] 2.4 Implement blog list page and single-post page shell in `app/src/ui/`
  - [ ] 2.5 Add health endpoints for readiness/liveness probes in `app/src/web/`
- [ ] 3.0 Implement GitHub Markdown ingestion, parsing, caching, and refresh behavior
  - [ ] 3.1 Define content source configuration (repo/branch/path/raw HTTPS base) in `app/src/config.rs`
  - [ ] 3.2 Implement raw HTTPS fetcher for markdown files from public GitHub content in `app/src/content/`
  - [ ] 3.3 Implement front matter + markdown parser and conversion pipeline in `app/src/content/`
  - [ ] 3.4 Implement cache store with startup sync and stale-while-revalidate reads in `app/src/content/`
  - [ ] 3.5 Implement periodic background refresh with configurable interval/timeout/retry/jitter in `app/src/content/`
- [ ] 4.0 Add filtering, theming, validation, and resilience requirements from the PRD
  - [ ] 4.1 Enforce required metadata validation (`title`, `date`, `tags`, `slug`, `summary`) in `app/src/domain/`
  - [ ] 4.2 Implement tag/topic filtering on the blog list (`nix`, `k8s`, `iot`, etc.)
  - [ ] 4.3 Implement light/dark theme toggle and persisted preference in browser storage
  - [ ] 4.4 Implement graceful fallback behavior when refresh/fetch fails (serve last known good content)
  - [ ] 4.5 Decide and implement invalid front matter handling policy (deferred PRD open question)
- [ ] 5.0 Add tests and documentation for developer and operator workflows
  - [ ] 5.1 Add unit tests for domain validation and parsing rules near `app/src/` modules
  - [ ] 5.2 Add unit tests for content fetch/cache/refresh logic near `app/src/content/`
  - [ ] 5.3 Add integration tests in `app/tests/` for routes, post rendering, filtering, and fallback behavior
  - [ ] 5.4 Add docs for local development, content repo contract, and runbook basics in `docs/`
  - [ ] 5.5 Add docs for theme behavior, failure modes, and operational troubleshooting
- [x] 6.0 Implement Nix, build, and deployment artifacts
  - [x] 6.1 Implement root `flake.nix` inputs/overlay structure (`nixpkgs`, `flake-utils`, `fenix`)
  - [x] 6.2 Define shared fenix stable Rust toolchain with required components for dev/build
  - [x] 6.3 Expose `devShells.default` with Rust toolchain plus repo tooling (`just`, `jq`, `git`, `jujutsu`, `pkg-config`, `openssl`)
  - [x] 6.4 Expose flake package output for the website app
  - [x] 6.5 Expose flake output for layered container image build
  - [x] 6.6 Define the layered image runtime contract in `flake.nix` (command, env defaults, exposed port)
  - [x] 6.7 Create/update `infra/helm/narbuto/` templates/values for image, env config, probes, and content refresh settings
- [ ] 7.0 Validate end-to-end behavior against PRD success metrics
  - [ ] 7.1 Validate app behavior locally: landing page, blog listing/detail, filtering, theme persistence
  - [ ] 7.2 Validate resilience behavior with simulated GitHub fetch failures and cache fallback
  - [x] 7.3 Validate `flake.nix` evaluation, dev shell, and both outputs (package + layered container image)
  - [ ] 7.4 Validate container run behavior and Helm chart configuration consistency
  - [ ] 7.5 Cross-check implementation against PRD success metrics and document gaps/follow-ups
