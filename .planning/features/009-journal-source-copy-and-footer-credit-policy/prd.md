---
type: prd
feature_id: 009
feature_slug: journal-source-copy-and-footer-credit-policy
status: completed
change_type: feature
version_bump: minor
version_targets:
  - app/Cargo.toml
  - app/package.json
created: 2026-05-15
updated: 2026-05-15
---

# Product Requirements Document (PRD): Journal Source Copy Update and Footer Credit Policy

## 1. Introduction / Overview
The landing page currently contains text that says journal/build content is "Build logs pulled from GitHub." This should be replaced with user-facing copy that says the content represents "My after school journeys" and points users to the source GitHub repository where journal posts come from.

This feature also defines what footer text should be shown regarding ownership and optional credits (for example Dioxus, Tailwind, DaisyUI).

## 2. Goals
- Replace the current build-log wording with "My after school journeys" messaging.
- Show a clear link to the GitHub repository that already powers journal content.
- Reuse existing repository URL knowledge in the app (no duplicate source-of-truth config).
- Add footer text that includes copyright and only includes framework/library credits if required.
- Keep behavior and copy testable.

## 3. User Stories
- As a visitor, I want clear wording that explains what the journal content is.
- As a visitor, I want a direct link to the source repository for transparency.
- As the site owner, I want the app to reuse existing repo configuration so maintenance stays simple.
- As the site owner, I want footer content to include ownership and legal-safe credit guidance without unnecessary clutter.

## 4. Functional Requirements
1. Replace the existing "Build logs pulled from GitHub" section content (title and related body text) with copy centered on "My after school journeys."
2. The updated section must include a visible link to the GitHub repository that is already used by the application to fetch journal logs.
3. The repo link must be constructed from existing app data/config used for journal fetching, not from a second hardcoded repo value.
4. The link must be user-clickable in the rendered UI and open the target repository URL correctly.
5. If there are automated tests that assert the old string/content, those tests must be updated to assert the new wording and/or new link behavior.
6. Footer text must include ownership text equivalent to `© Simonas Narbutas 2026`.
7. Footer credits for Dioxus/Tailwind/DaisyUI must be included only if required by license/compliance needs; if not required, keep footer minimal.
8. If optional credits are not shown by default, the decision must be documented in code comments or project docs where footer copy is defined.

## 5. Technical Requirements
- Implement in the existing Dioxus app structure.
- Reuse current repo URL construction logic or shared source values already used for journal fetch URLs.
- Avoid introducing new config files or environment variables for this feature.
- Keep copy values easy to update in one location.
- Ensure link rendering works in SSR output.
- Update or add focused tests for changed copy and repository link rendering where tests exist.

## 6. Non-Goals (Out of Scope)
- Changing how journals are fetched from GitHub.
- Adding new journal data sources.
- Redesigning unrelated landing page sections.
- Performing a full legal audit of all third-party dependencies.

## 7. Design Considerations
- Keep language personal and clear: "My after school journeys."
- Place the repository link close to the section text so source attribution is obvious.
- Keep footer visually simple and consistent with current page style.
- Avoid overloading footer with credits unless required.

## 8. Technical Considerations
- There may already be helper logic for GitHub URLs; reuse it to avoid drift.
- If tests currently rely on exact old copy, copy updates can cause test failures and must be updated in same change.
- If the repo URL can ever be missing, define a safe fallback (hide link or show neutral text) based on existing app behavior.
- License attribution requirements for Dioxus/Tailwind/DaisyUI should be quickly confirmed before finalizing footer copy.

## 9. Release / Versioning Impact
- Change type: feature
- Required version bump: minor
- Likely version targets:
  - app/Cargo.toml
  - app/package.json

## 10. Success Metrics
- The old "Build logs pulled from GitHub" wording no longer appears in the UI.
- The section displays "My after school journeys" messaging.
- Users can click through to the correct source GitHub repository from the section.
- Footer shows ownership text and only shows extra framework credits when required.
- Existing relevant tests pass with updated expectations.

## 11. Open Questions
- What exact final sentence/copy should accompany "My after school journeys" besides the heading?
- Should the repository link open in the same tab or a new tab?
- Where should the license/credit decision be documented if credits are omitted (code comment vs. docs file)?
