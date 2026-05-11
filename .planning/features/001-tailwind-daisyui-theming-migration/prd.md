---
type: prd
feature_id: 001
feature_slug: tailwind-daisyui-theming-migration
status: draft
created: 2026-05-11
updated: 2026-05-11
---

# Product Requirements Document (PRD): Replace Current Theming with Tailwind + daisyUI

## 1. Introduction / Overview
This feature replaces the app’s current styling/theming approach with a Tailwind CSS + daisyUI stack across the entire application.

This is a new unpublished app, so backward visual compatibility is not required. The goal is to fully migrate all screens/components, remove old styling code, and provide runtime theme selection from the app status bar.

## 2. Goals
- Use Tailwind CSS as the utility-first styling foundation.
- Use daisyUI default components/themes (minimal to no custom design system work).
- Migrate the full app UI (all pages, layouts, and reusable components).
- Add a status bar theme dropdown so users can select and apply a theme at runtime.
- Support configuring the allowed dropdown themes from daisyUI built-in theme names (while always keeping `light`/`dark` available).
- Remove legacy styling approach and unused style files/config.
- Leave the app in a clean, consistent, maintainable styling state.

## 3. User Stories
- As a developer, I want one consistent styling stack so I can build and maintain UI faster.
- As a developer, I want daisyUI defaults available so I can ship common UI patterns without custom CSS.
- As a product owner, I want the whole app migrated so there is no split between old and new styling systems.
- As a user, I want to pick a theme from a status bar dropdown and see it applied immediately.

## 4. Functional Requirements
1. Tailwind CSS must be installed and configured for the project build system.
2. daisyUI must be installed and enabled as a Tailwind plugin.
3. The status bar must include a theme dropdown listing available themes.
4. Theme dropdown options must come from configured daisyUI built-in theme names, with `light` and `dark` always available.
5. Selecting a theme from the dropdown must apply that theme immediately without page reload.
6. Theme selection must persist for the current user/session (for example via local storage or equivalent).
7. All app routes/pages must render using Tailwind/daisyUI-based styling.
8. Shared UI elements (navigation, forms, buttons, cards, tables, modals, alerts, etc.) must be migrated to Tailwind/daisyUI patterns.
9. Existing styling implementation (legacy CSS/SCSS/framework/CSS-in-JS theme usage) must be removed once replacement is complete.
10. Any components no longer used after migration must be deleted.
11. No dependency on old theme tokens/providers/utilities may remain in runtime code.
12. The app must build and run successfully after migration.

## 5. Technical Requirements
- Add and configure Tailwind according to framework tooling best practices.
- Configure Tailwind content paths to include all source files that render UI.
- Add daisyUI plugin in Tailwind config using default daisyUI behavior.
- Keep custom Tailwind theme extensions minimal unless required for functionality.
- Configure daisyUI built-in themes in Tailwind output.
- Implement status bar dropdown wiring to active theme state.
- Persist selected theme in a stable client-side mechanism.
- Replace style usage incrementally but ensure final merge state contains no legacy styling path.
- Remove obsolete packages/configuration tied to old styling approach.
- Ensure CI/build scripts continue to pass with the new stack.

## 6. Non-Goals (Out of Scope)
- Preserving the current visual look and feel.
- Building a custom branded design system for v1.
- Creating advanced theme switching (e.g., multi-tenant theming, runtime brand packs).
- Large UX redesign discussions beyond what is needed to complete migration.

## 7. Design Considerations
- daisyUI defaults are preferred.
- Consistency across screens is more important than matching previous visual details.
- Use existing daisyUI component conventions first before custom classes.

## 8. Technical Considerations
- Migration touches many files; use small reviewable PRs or clear commits by area (layout, forms, tables, etc.).
- Remove dead code aggressively to avoid dual-stack maintenance.
- Watch for framework-specific integration points (SSR/hydration/build pipelines) when replacing global styles.
- Confirm there are no lingering imports of legacy style files.

## 9. Success Metrics
- 100% of user-facing app screens are styled via Tailwind/daisyUI.
- 0 runtime usage of legacy styling system.
- 0 legacy styling dependencies remaining in package manifests (unless required for unrelated non-UI usage).
- Build/test pipeline passes after migration.
- Theme dropdown is visible in the status bar and can switch between available themes.
- Selecting a theme applies it immediately and persists after refresh.
- Basic manual QA across major flows shows no blocking UI issues.

## 10. Open Questions
- Which package manager and exact framework version are in use (for final install/config commands)?
- What is the initial configured theme list for `NARBUTO_THEMES` in each environment?
- Should dark mode be enabled now via daisyUI, or postponed?
- Are there any third-party components that require custom wrappers for Tailwind/daisyUI compatibility?
