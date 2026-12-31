---
id: T2941
title: Typography — Research the default font collection shipped with Rouge
status: in-progress
owner: t2941-font-research
area: kit
created: 2026-12-31
updated: 2026-12-31T11:48Z
---

## Goal

Research and propose concrete options for the default collection of fonts shipped in the Rouge OS image, beyond the already-decided system UI font (Rouge System, D232) and default monospace chain (Commit Mono, then Noto Sans Mono, then DejaVu Sans Mono, D492).

Owner, 2026-12-31 (T2870 thread):

"Or should we ship a few mono fonts with the OS regardless?"

"By the way, we haven't discussed default fonts that Rouge will ship with. Get lead coordinator to schedule a task/agent to research and offer options."

Do not reopen D232 (UI font) or D492 (default monospace chain).

Starting from what the image already ships today (os/docs/fonts.md: Noto and Noto CJK ~205 MB, DejaVu, Liberation, GNU FreeFont, TeX Gyre, emoji), research and compare:
- What roles a desktop OS needs out of the box: documents and PDFs (metric-compatible replacements for Arial, Times New Roman, Courier New, Calibri, Cambria, Georgia, Verdana so web pages and office files do not reflow), editorial serif and humanist/geometric sans for writing/presentations/web, extra monospace fonts for editors/terminals (e.g. JetBrains Mono, IBM Plex Mono, Fira Code, Geist Mono), math/symbols, and world scripts.
- What macOS and major Linux desktops ship, and which open-source (SIL OFL 1.1 / Apache-2.0) families give the best quality-to-size ratio without cluttering font pickers or bloating the immutable image.
- Image disk footprint (compressed OCI download + uncompressed on-disk size, checked with OS) and clean licensing (D477).
- Whether anything currently inherited from freedesktop-sdk (e.g. GNU FreeFont, TeX Gyre) is redundant or worth keeping.

Present 2 to 3 clear curated tiers (for example Lean, Balanced, and Creator/Dev) with exact families, licenses, and size impact in a cold-reader-checked question in the owner's Tasks inbox (with an Open Preview specimen sheet if helpful).

## Done when

- [ ] Audit all fonts currently shipped on the Rouge image (os/docs/fonts.md) with their sizes, roles, and licenses
- [ ] Research open-source (OFL/Apache) font families covering web/office metric compatibility, serif/sans writing families, optional extra monospace coding fonts, math/symbols, and world scripts
- [ ] Coordinate with OS on compressed/uncompressed image size cost and licensing (D477)
- [ ] Post a cold-reader-checked decision question in the owner's Tasks inbox with concrete curated options (and an optional specimen preview) without reopening D232 or D492

## Log

- 2026-12-31T11:47Z assigned: t2941-font-research
- 2026-12-31T11:48Z started
- 2026-12-31T11:48Z Read the image's font elements. Carlito and Caladea (Calibri and Cambria stand-ins) are already in the image through freedesktop-sdk's platform. A set can be left out at image composition without patching. Now measuring every family from the pinned upstream releases.
