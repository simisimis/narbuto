---
type: task
feature_id: 001
feature_slug: tailwind-daisyui-theming-migration
task_id: 001
task_slug: install-tailwind-daisyui-base-stack
status: completed
created: 2026-05-11
updated: 2026-05-11
---

# Task 001: Install and configure Tailwind + daisyUI base stack

## Objective
Set up Tailwind CSS and daisyUI in the project so the app can render styles from the new stack.

## Context links
- PRD: `../prd.md`
- Tasks overview: `../tasks.md`

## Scope
### In scope
- Add Tailwind and daisyUI dependencies.
- Add/update Tailwind config and content paths.
- Add daisyUI plugin.
- Ensure base/global stylesheet imports Tailwind layers.
- Verify project builds and runs.

### Out of scope
- Full component/page migration.
- Theme dropdown UI implementation.

## Step checklist
- [x] Detect framework/build setup and package manager.
- [x] Install Tailwind CSS and daisyUI.
- [x] Create/update Tailwind config with correct content globs.
- [x] Enable daisyUI plugin in Tailwind config.
- [x] Wire Tailwind directives into global stylesheet.
- [x] Run build/start checks.

## Acceptance criteria
- Tailwind and daisyUI are installed and configured.
- Tailwind classes and daisyUI component classes render in the app.
- Build/start checks pass with no styling stack blockers.

## Implementation notes
- Keep config minimal and framework-aligned.
- Avoid custom theme extension unless required for functional reasons.

## Completion notes
- Added Node/Tailwind toolchain files: `package.json`, `package-lock.json`, `tailwind.config.js`.
- Added Tailwind entry stylesheet at `src/ui/styles.css` and generated output at `src/ui/styles.generated.css`.
- Wired generated global stylesheet into server-rendered HTML via `include_str!` in `src/ui/mod.rs`.
- Added initial daisyUI class usage on topbar actions (`btn`, `btn-ghost`, `btn-sm`) to confirm runtime rendering.
- Verified with:
  - `cd app && nix shell nixpkgs#nodejs --command sh -c 'npm install --no-audit --no-fund && npm run build:css'`
  - `cd app && cargo check`
  - `cd app && cargo test -q`
