# Content Repository Contract

Narbuto ingests content from:
`https://api.github.com/repos/<repository>/contents/<path>?ref=<branch>`

## Required structure
```text
<path>/
  <slug-a>/
    1-intro.md
    2-build-log.md
    notes.md
  <slug-b>/
    1-overview.md
```

- `<slug>` is discovered from directory names under `<path>`.
- Only `*.md` files are ingested.
- Files are merged per slug in deterministic order:
  1. Numeric prefix order for `N-*.md`
  2. Lexicographic fallback (case-insensitive)

## Required front matter
Each merged project document must start with YAML front matter:

```yaml
---
title: "Project title"
date: "2026-05-01"
tags: ["iot", "rust"]
summary: "Short summary"
status: "backlog" # backlog | ongoing | done
slug: "optional-slug-override"
---
```

Rules:
- `title`, `date`, `tags`, `summary`, `status` are required.
- `slug` is optional; defaults to directory slug.
- `slug` must be lowercase letters/numbers/hyphens, no leading/trailing hyphen, no `--`.
- `date` must be valid `YYYY-MM-DD`.
- `tags` must be non-empty, trimmed; duplicates are removed case-insensitively.
