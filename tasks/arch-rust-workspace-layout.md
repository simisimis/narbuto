# Architecture: Rust Workspace and Build Layout

Related product document: `tasks/prd-rust-learning-home-website.md`.

## Purpose
Define implementation structure that supports the PRD while keeping code modular, testable, and easy to evolve.

Document ownership:
- PRD owns product scope, goals, and success metrics.
- This architecture document owns implementation structure and technical organization.

## Scope
- Repository layout
- Crate boundaries and responsibilities
- Testing and documentation placement
- Nix flake toolchain/build outputs
- Content refresh implementation strategy (without locking final tuning values)

## Architectural Decisions

### AD-01: Rust workspace at repository root
Use a workspace to separate application entrypoint from reusable libraries.

Recommended layout:

```text
.
├── Cargo.toml                     # workspace root
├── flake.nix
├── docs/                          # architecture, runbooks, ADRs
├── apps/
│   └── web/
│       └── src/main.rs            # axum bootstrap and composition root
├── crates/
│   ├── ui/                        # dioxus pages/components/theme
│   ├── content/                   # github markdown fetch, parse, cache
│   ├── domain/                    # models, validation, business rules
│   └── web-core/                  # handlers, services, app errors
├── tests/                         # cross-crate integration tests
├── helm/
│   └── narbuto/
└── tasks/
```

### AD-02: Keep `main.rs` thin
`apps/web/src/main.rs` should only handle:
- config loading
- dependency wiring/app state
- router construction
- startup and shutdown

Business logic belongs in `crates/*` to preserve testability and reuse.

### AD-03: Testing strategy
- Unit tests next to crate source modules.
- Integration and behavior tests in top-level `tests/`.
- Focus areas:
  - front matter validation (`date` required)
  - markdown parsing and rendering safety
  - cache fallback behavior during fetch failures
  - tag filtering behavior

### AD-04: Documentation strategy
- `docs/architecture/`: system and component overviews.
- `docs/runbooks/`: operations and deployment procedures.
- `docs/adr/`: architecture decision records (one file per key decision).

Minimum docs expected during implementation:
- local dev run instructions
- content repo contract (branch/path/front matter rules)
- deployment notes for Docker + Helm

### AD-05: Nix and toolchains
- `flake.nix` is required at repository root.
- Use `github:nix-community/fenix` for Rust toolchain in dev shell and build.
- Flake outputs must include:
  - Rust package output for the website app
  - layered Docker image output for deployment/publishing

### AD-06: Content refresh behavior
Implement:
- startup sync
- fixed interval background refresh
- stale-while-revalidate serving
- timeout/retry/jitter controls

Do not lock exact numeric defaults here; finalize in Helm chart hardening.

## Dependency Direction
- `apps/web` depends on `web-core`, `ui`, `content`, `domain`.
- `web-core` depends on `content` and `domain`.
- `content` depends on `domain`.
- `ui` should consume view models from `domain`/`web-core` interfaces as needed.
- `domain` should be dependency-light and framework-agnostic.

## Out of Scope
- Detailed endpoint list
- Exact crate public APIs
- Helm value defaults and resource sizing

## Follow-up Implementation Checklist
1. Create workspace `Cargo.toml` and crate scaffolding.
2. Add `flake.nix` with fenix-based dev shell and build outputs.
3. Add Apache 2.0 `LICENSE` at repository root.
4. Implement content contract and parser validation.
5. Add initial integration tests in `tests/`.
6. Add baseline docs in `docs/`.
