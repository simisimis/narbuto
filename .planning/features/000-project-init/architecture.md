---
type: architecture
feature_id: 000
feature_slug: project-init
status: completed
created: 2026-05-07
updated: 2026-05-07
---

# Architecture: Rust Application Layout

Related product document: `prd.md`.

## Purpose
Define an implementation structure that supports the PRD while keeping the codebase simple, modular, testable, and easy to evolve.

Document ownership:
- PRD owns product scope, goals, and success metrics.
- This architecture document owns implementation structure and technical organization.

## Scope
- Repository layout
- Application/module boundaries and responsibilities
- Testing and documentation placement
- Nix flake toolchain/build outputs
- Content refresh implementation strategy (without locking final tuning values)

## Architectural Decisions

### AD-01: Keep the Rust application self-contained under `app/`
This repository currently has one deployable Rust application: the website.
Keep all Rust package metadata and source inside `app/` instead of using a root Cargo workspace.

Why:
- keeps Rust-specific files out of the repo root
- makes it obvious where the application lives
- reduces top-level clutter
- still leaves room to introduce a workspace later if a second Rust package appears

Recommended layout:

```text
.
├── flake.nix
├── docs/
├── infra/
│   └── helm/
│       └── narbuto/
├── app/
│   ├── Cargo.toml                 # primary Rust package for the website
│   ├── Cargo.lock                 # package lockfile
│   ├── src/
│   │   ├── main.rs                # startup/shutdown only
│   │   ├── lib.rs                 # app assembly and module exports
│   │   ├── config.rs              # runtime config
│   │   ├── domain/                # models, validation, business rules
│   │   ├── content/               # github markdown fetch, parse, cache, refresh
│   │   ├── web/                   # axum router, handlers, health endpoints
│   │   └── ui/                    # dioxus pages, components, theme behavior
│   └── tests/                     # integration and end-to-end behavior tests
├── .planning/
│   └── features/
│       └── 000-project-init/
│           ├── prd.md
│           ├── tasks.md
│           ├── architecture.md
│           └── tasks/
└── LICENSE
```

### AD-02: Prefer internal modules over separate crates until boundaries harden
Use internal modules inside `app/src/` for the first implementation pass:
- `domain`
- `content`
- `web`
- `ui`
- `config`

Do **not** split these into separate crates initially.
Extract a module into its own crate only if one of these becomes true:
- a second binary/tool needs it
- compile times or dependency isolation become a real pain point
- the API boundary becomes stable enough to justify crate-level separation

This avoids premature abstraction while preserving a clean design.

### AD-03: Keep `main.rs` thin
`app/src/main.rs` should only handle:
- config loading
- dependency wiring/app state creation
- router construction handoff
- startup and shutdown

Business logic should live in `app/src/lib.rs` and submodules.

### AD-04: Module responsibility split
Use the following responsibilities inside `app/src/`:

- `config/` or `config.rs`
  - app configuration
  - GitHub content source settings
  - refresh interval/timeout/retry tuning
  - environment/config parsing helpers

- `domain/`
  - post metadata types
  - validation rules
  - filtering/tag domain logic
  - dependency-light shared models

- `content/`
  - GitHub raw content fetching
  - front matter parsing
  - Markdown-to-HTML conversion pipeline
  - cache storage and background refresh

- `web/`
  - Axum router
  - handlers
  - health/readiness/liveness endpoints
  - app errors and HTTP-facing service wiring

- `ui/`
  - Dioxus page composition
  - reusable components
  - theme behavior
  - view-oriented formatting helpers

### AD-05: Testing strategy
- Unit tests should live next to modules in `app/src/**`.
- Integration and behavior tests should live in `app/tests/`.
- Focus areas:
  - front matter validation (`date` required)
  - markdown parsing and rendering safety
  - cache fallback behavior during fetch failures
  - tag filtering behavior
  - route and page rendering behavior

### AD-06: Documentation and operations layout
- `docs/architecture/`: system and component overviews.
- `docs/runbooks/`: operations and deployment procedures.
- `docs/adr/`: architecture decision records (one file per key decision).
- `infra/helm/`: deployment chart(s) and values.
- image packaging is defined in `flake.nix`, not a separate `Dockerfile`.

Minimum docs expected during implementation:
- local dev run instructions
- content repo contract (branch/path/front matter rules)
- deployment notes for `flake.nix` image outputs + `infra/helm/`

### AD-07: Nix and toolchains
- `flake.nix` is required at repository root.
- Use `github:nix-community/fenix` for Rust toolchain in dev shell and build.
- Flake should build the Rust package from `app/`.
- Flake outputs must include:
  - Rust package output for the website app
  - layered container image output for deployment/publishing

### AD-08: Content refresh behavior
Implement:
- startup sync
- fixed interval background refresh
- stale-while-revalidate serving
- timeout/retry/jitter controls

Do not lock exact numeric defaults here; finalize in Helm chart hardening.

## Module Dependency Direction
Within the `app` crate, dependencies should flow like this:
- `main` depends on `lib` assembly helpers and config bootstrapping.
- `web` depends on `content`, `domain`, and `ui`.
- `content` depends on `domain`.
- `ui` should consume domain/view models without owning fetch or persistence logic.
- `domain` should remain dependency-light and framework-agnostic.

## Out of Scope
- Detailed endpoint list
- Exact public function signatures
- Helm value defaults and resource sizing
- Premature extraction into multiple crates

## Follow-up Implementation Checklist
1. Add `app/Cargo.toml`, `app/Cargo.lock`, and `app/src/` module scaffolding.
2. Add `app/tests/` for integration coverage.
3. Add `flake.nix` with fenix-based dev shell and build outputs pointed at `app/`.
4. Add `infra/helm/` scaffolding.
5. Add Apache 2.0 `LICENSE` at repository root.
6. Implement content contract and parser validation.
7. Add baseline docs in `docs/`.
