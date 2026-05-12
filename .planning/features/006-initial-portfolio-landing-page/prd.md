---
type: prd
feature_id: 006
feature_slug: initial-portfolio-landing-page
status: completed
change_type: feature
version_bump: minor
version_targets:
  - app/Cargo.toml
  - app/package.json
created: 2026-05-12
updated: 2026-05-12
---

# Product Requirements Document (PRD): Single-Page Portfolio Home with Journal

## 1. Introduction / Overview
Rework the site into a simpler portfolio experience centered on one main server-rendered page at `/`.

The home page should contain the primary sections for the personal site in one scrollable page. Navigation should use anchor links for internal sections rather than separate `/about` or `/contact` pages.

The journal should remain a separate destination at `/journal`.

The home page should stay intentionally minimal. The about section should not repeat a full resume or LinkedIn profile. It should contain a photo, short placeholder text, and a clean layout that leaves room to refine content later.

## 2. Goals
- Replace the split home/about structure with one cleaner single-page home.
- Keep navigation simple: `About | Contact | Journal | 🎨`.
- Use anchor links for internal home-page navigation.
- Keep the about section concise and visual rather than wordy.
- Keep journal as a separate page.
- Preserve the landing-page visual direction, including the background animation feature planned for the home page.

## 3. User Stories
- As a visitor, I want one clear home page that I can scan and scroll.
- As a visitor, I want About and Contact to jump me to the relevant parts of the page.
- As a visitor, I want Journal to remain easy to find as a separate section of the site.
- As the site owner, I want the about content to stay brief instead of duplicating my CV or LinkedIn.
- As the site owner, I want to keep a strong visual landing experience on the main page.

## 4. Functional Requirements
1. The site must have a top header on the main user-facing pages.
2. The header must show `Simonas Narbutas` on the left.
3. The site name in the header must link to `/`.
4. The header must show `About`, `Contact`, `Journal`, and the theme selector on the right.
5. `About` must link to `/#about`.
6. `Contact` must link to `/#contact`.
7. `Journal` must link to `/journal`.
8. The theme selector must continue to work with the existing theme behavior.
9. The home page at `/` must contain the main landing headline.
10. The home page must be a single scrollable page rather than splitting About and Contact into separate routes.
11. The home page must include an `about` section with a stable anchor target.
12. The home page must include a `contact` section with a stable anchor target.
13. The about section must include a photo area and short placeholder text only.
14. The about section must not include long resume-style or CV-style content in this feature.
15. The contact section must contain external public profile links only.
16. The site must not introduce email capture, contact forms, or resume download in this feature unless requirements change later.
17. The journal routes and content behavior must continue to work.
18. The home page must remain responsive and usable on mobile and desktop.
19. The home page must include a full-page or full-viewport background animation layer behind the main content.
20. The animation layer must not be boxed into a single card or panel.
21. The animation concept must use slow-falling tetromino-like or polyomino-like shapes that imply constant building in progress.
22. The animation must feel abstract and design-led rather than like a playable game.
23. The animation must avoid scoreboards, line clears, bright arcade styling, or other explicit game UI cues.
24. The main text content must remain readable over the animated background.
25. The photo should be provided as a static asset served from the app rather than embedded directly in code.

## 5. Technical Requirements
- Implement the home page and journal pages in the existing Dioxus SSR app structure.
- Reuse the current styling stack already present in the repo.
- Render the home page shell with SSR first so the page is readable before any client animation starts.
- Implement the landing animation with a browser-mounted canvas layer and small client-side JavaScript rather than Dioxus WASM.
- Mount the canvas animation only on `/`.
- Drive the animation loop with `requestAnimationFrame`.
- Keep the animation implementation understandable and maintainable for junior developers.
- Respect `prefers-reduced-motion` so the home page remains usable without motion.
- Keep home-page content in normal DOM layout above the background layer.
- Keep social/profile link data easy to update in code.
- Add or use a static asset location for the profile photo.
- Preferred photo location: `app/static/images/profile.jpg` served at `/static/images/profile.jpg`.
- Preserve existing theme persistence behavior.
- Preserve existing `/journal` and `/journal/{slug}` routing behavior.

## 6. Non-Goals (Out of Scope)
- Building a full SPA framework or client-side router.
- Adding a contact form.
- Adding email capture or lead generation.
- Adding a resume download flow.
- Replacing the journal feature.
- Building a literal game or interactive playable background.
- Heavy 3D scenes or dependency-heavy motion systems.

## 7. Design Considerations
- The home page should feel bold but calm.
- Motion should attract attention without overwhelming the text.
- The page should communicate ongoing construction as a positive, intentional state.
- The about section should be visually clean and concise.
- The contact section should stay simple.
- The overall look should support the existing theme system while still feeling intentional in darker themes.

### Agreed first-pass page brief
- Main information architecture:
  1. `/` = single-page home.
  2. `/journal` = project notes.
- Shared header structure:
  - left: `Simonas Narbutas`
  - right: `About | Contact | Journal | 🎨 theme dropdown`
- Home page structure:
  - top landing hero with main headline
  - `#about` section with photo + short placeholder text
  - `#contact` section with public profile links
  - full-page animated background behind the content
- About section direction:
  - one image/photo area on one side
  - one short text block on the other side
  - no long biography in this first version
- Contact section direction:
  - concise list of social/profile links only
- Animation direction:
  - slow-falling tetromino-like or polyomino-like pieces
  - abstract and subdued rather than playful arcade visuals
  - pieces may stack, collide, fade, and respond to viewport size without becoming a literal game
  - canvas runs only in the browser while the SSR page remains the readable base layer

## 8. Technical Considerations
- The landing animation should use a client-side canvas mounted behind the home-page content.
- The animation should be layered behind the content and should not interfere with pointer interaction.
- The home page should remain visually strong if motion is disabled or JavaScript fails to load.
- Reduced-motion handling should be explicit and testable.
- Header active-state behavior should stay deterministic and testable in SSR output.
- The canvas implementation should handle resize behavior, tab visibility, and performance limits deliberately.
- Static image serving should be simple and cacheable.

## 9. Release / Versioning Impact
- Change type: feature
- Required version bump: minor
- Likely version targets:
  - app/Cargo.toml
  - app/package.json

## 10. Success Metrics
- The home page is clearly a single-page portfolio entry point.
- About and Contact navigation jump to the intended sections.
- The about section stays concise and does not read like a resume.
- Journal remains easy to discover as a separate page.
- The background animation reads as constant building in progress without feeling like a game screen.
- The site remains readable and responsive.

## 11. Open Questions
- What exact social/profile URLs and labels should be shown first?
- Which actual profile photo file should be used first?
- What exact placeholder text should appear beside the photo in the about section?
- No blocking routing, layout, or asset-location questions remain for planning.