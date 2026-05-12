---
type: task
feature_id: 005
feature_slug: add-theme-label-to-selector
task_id: 03
task_slug: implement-responsive-desktop-and-mobile-label-behavior
status: completed
created: 2026-05-12
updated: 2026-05-12
---

# Task 03: Implement final header layout and palette-only selector cue

## Objective
Implement the final single-line header layout and palette-only selector cue using the existing styling system.

## Context links
- PRD: `../prd.md`
- Task overview: `../tasks.md`

## Scope
### In scope
- Keep the header on a single horizontal row.
- Keep `Narbuto` left-aligned.
- Place `Journal` in the center.
- Show only the palette emoji to the left of the dropdown on all device sizes.
- Keep the dropdown aligned to the right side of the header.
- Preserve accessible naming for the select control.

### Out of scope
- Custom animation or advanced responsive transitions.
- New icon library work beyond what the project already supports.

## Step checklist
- [x] Keep the header on one horizontal row.
- [x] Center `Journal` while keeping `Narbuto` left and the theme selector right.
- [x] Replace `Theme 🎨` / `🎨 Theme` labeling with palette emoji only.
- [x] Verify the select keeps an accessible name while the visible cue is icon-only.

## Acceptance criteria
- Header stays on one line.
- `Narbuto` is left-aligned.
- `Journal` is visually centered.
- Palette emoji appears to the left of the dropdown on all device sizes.
- Dropdown remains aligned to the right.
- The select control remains accessible.

## Implementation notes
- Prefer layout styles that do not depend on rebuilding Tailwind assets.
- Avoid duplicating selector logic while changing presentation.
- Keep the select ID and script integration unchanged.

## Completion notes
- Added a dedicated handwritten header layout stylesheet to keep the header on one line without depending on Tailwind regeneration.
- Updated the shared header to three zones: left (`Narbuto`), center (`Journal`), and right (theme selector).
- Simplified the visible theme cue to palette emoji only, placed left of the dropdown on all device sizes.
- Preserved the select `aria-label`, `id`, and theme-selection script wiring.
