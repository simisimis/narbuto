---
type: prd
feature_id: 002
feature_slug: dioxus-ui-migration
status: completed
created: 2026-05-11
updated: 2026-05-11
---

# Product Requirements Document (PRD): Migrate UI Rendering to Dioxus Components

## 1. Introduction / Overview
The current app renders UI by manually building HTML strings in `app/src/ui/mod.rs`. The project PRD and architecture require a Rust stack using Axum + Dioxus for UI composition. This feature migrates UI rendering from string templates to Dioxus components while preserving existing routes and behavior.

## 2. Goals
- Align implementation with project architecture by using Dioxus for UI rendering.
- Replace manual HTML string building with reusable Dioxus components.
- Preserve existing UX behavior (landing page, journal list/detail, filters, theme dropdown).
- Keep server/runtime architecture simple and maintainable.

## 3. User Stories
- As a maintainer, I want UI code in reusable components so changes are safer and faster.
- As a maintainer, I want the implementation to match documented architecture to reduce confusion.
- As a visitor, I want pages to behave the same after migration.

## 4. Functional Requirements
1. The UI layer must use Dioxus components for page rendering.
2. Existing routes must continue to work: `/`, `/journal`, `/journal/{slug}`, `/health`, `/metrics`.
3. Landing page content and structure must remain functionally equivalent.
4. Journal list page must continue to support tag filtering via `?tag=<value>`.
5. Journal detail page must continue to render a specific post by slug.
6. Not-found journal slug must continue returning HTTP 404 with a clear message.
7. Theme dropdown must remain visible and functional, including persisted preference via browser storage.
8. Current status badge mapping (`backlog`, `ongoing`, `done`) must be preserved.
9. Existing safety behavior for user-displayed text (escaping/safe rendering) must be preserved or improved.

## 5. Technical Requirements
- Add Dioxus dependencies required for server-side rendering in the existing Rust app.
- Refactor `app/src/ui/` into component-oriented modules (page + shared components).
- Integrate Dioxus rendering into existing Axum handlers without changing API contracts.
- Keep static style delivery compatible with current Tailwind/daisyUI output.
- Keep content and domain modules unchanged except where strictly needed for UI integration.
- Add or update tests to verify route behavior and key HTML/content expectations after migration.

## 6. Non-Goals (Out of Scope)
- Full visual redesign.
- Changing content source strategy (GitHub fetch/refresh behavior).
- Adding new product features (search, auth, comments, CMS).
- Replacing Axum routing/runtime.

## 7. Design Considerations
- Preserve current layout hierarchy and page information architecture.
- Prefer small reusable components for header, filter controls, badges, and post cards.
- Maintain responsive behavior and theme usability on desktop and mobile.

## 8. Technical Considerations
- Minimize migration risk by moving one page at a time behind stable rendering entry points.
- Keep generated HTML deterministic where possible to reduce test fragility.
- Ensure Markdown post body rendering stays safe when inserted into page output.
- Validate no dead string-template helpers remain after migration.

## 9. Success Metrics
- `app/src/ui/` no longer uses manual full-page HTML string templates as primary rendering strategy.
- Dioxus is present in runtime dependencies and used by UI rendering paths.
- Existing integration tests for journal routes pass (or updated equivalents pass).
- Manual checks confirm: landing page, journal list filtering, journal detail, and theme persistence all work.
- No regression in health/metrics endpoints.

## 10. Open Questions
- Should migration include all routes in one PR or be split into smaller merge steps?
- Which Dioxus SSR integration pattern should be standardized for Axum in this repo?
- Do we require strict HTML snapshot tests, or behavior/content assertions only?
