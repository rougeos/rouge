# Public RFD Editions

Raw architecture decision records live in [`decisions/`](../../../../decisions/) and are strictly read-only from `web/`. They are written during day-to-day engineering and include internal process decisions, task numbers, and working notes.

This directory holds curated public editions for `/rfds` on the website. Only decisions with a file here marked `visibility: featured` or `visibility: public` appear on the public portal. All other records remain accessible in the repository on GitHub.

## File format

Name each file after its zero-padded decision ID (for example `D018.md`, `D501.md`) with this YAML front matter:

```yaml
---
id: D18
visibility: featured
sourceHash: 3c24fa897c65
title: "Building the OS from source with BuildStream"
summary: "One short sentence for the index."
tldr: "One or two plain sentences stating what was decided."
whyItMatters: "One or two concrete sentences explaining what this changes for a user or developer."
keyTradeoff: "One or two candid sentences naming the primary cost accepted."
---
```

The first 12 hex digits of the source file’s SHA-256 digest supply `sourceHash`. The index uses `summary` when provided and falls back to `tldr`. The Core decisions filter selects `featured` records. Set `visibility` to `internal` to keep a draft out of both views.

## Editorial rules

1. **Stay faithful to the raw record.** Every claim, status caveat, and measurement must match the backing file in `decisions/`.
2. **Use `{brand}` for the OS name.** Never hardcode the current working name in front matter or prose.
3. **Strip internal scaffolding.** Remove task numbers, open-question IDs, internal role labels, and local machine paths.
4. **Link carefully.** Link to other published RFDs using `/rfds/D...`. Link to unpublished raw records using `decisions/D...-slug.md` (rewritten to GitHub at build time).
5. **Check drift and hygiene.** Run `npm run check:rfds` and `npm run generate:rfds` from `web/` after any edit or whenever a source record in `decisions/` changes.
