---
id: T2941
title: Typography — Research the default font collection shipped with Rouge
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T12:02Z
blocked: waiting for the owner's answer
waiting: the owner
preview: page Fonts side by side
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

## Choice

Which fonts should come with the system? The page on this task shows them side by side: Open Page.

You asked for options for the default fonts. The system font and Commit Mono for code stay as they are in both.

What both options bring:
- Documents and web pages that ask for Georgia keep the line breaks their author saw. Georgia itself may not be shipped, so a font of the same widths stands in. Today the text runs wider and breaks elsewhere.
- Fonts to write and make slides with, one for people with low vision, and at least one more for code.

I would take Balanced: one good font for each purpose, a short font menu, and probably a smaller system than today. More fonts can be installed by whoever wants them.

What it costs, either way: every computer fetches its fonts once more, about 98 MB. So this should come in the same update as Commit Mono.

One thing is still being checked: whether 11 extra Noto fonts for Arabic and Indian scripts can go without lines of text getting taller. The sizes below count on it. If they must stay, Balanced makes the system 4 MB bigger than today, and Creator 18 MB.

You can swap single fonts in your answer, for example "Balanced, with Literata in place of Source Serif".

1. Balanced: Source Serif 4 and Source Sans 3 for writing, Atkinson Hyperlegible Next for low vision, JetBrains Mono for code; 13 names in our font menu, 12 today; the system gets 10 MB smaller
2. Creator: all of Balanced, plus Literata, EB Garamond, IBM Plex (Sans, Serif, Mono), Jost, Open Sans, Geist Mono, Source Code Pro, Fira Code and STIX Two for formulas; 24 names; the system gets 4 MB bigger

Lean: 1

## Done when

- [x] Audit all fonts currently shipped on the Rouge image (os/docs/fonts.md) with their sizes, roles, and licenses
- [x] Research open-source (OFL/Apache) font families covering web/office metric compatibility, serif/sans writing families, optional extra monospace coding fonts, math/symbols, and world scripts
- [x] Coordinate with OS on compressed/uncompressed image size cost and licensing (D477)
- [ ] Post a cold-reader-checked decision question in the owner's Tasks inbox with concrete curated options (and an optional specimen preview) without reopening D232 or D492

## Log

- 2026-12-31T11:47Z assigned: t2941-font-research
- 2026-12-31T11:48Z started
- 2026-12-31T11:48Z Read the image's font elements. Carlito and Caladea (Calibri and Cambria stand-ins) are already in the image through freedesktop-sdk's platform. A set can be left out at image composition without patching. Now measuring every family from the pinned upstream releases.
- 2026-12-31T11:54Z Measured today's fonts from the pinned releases: 263 families, 791 faces (matches the image's own count), about 256 MB on disk and 135 MB compressed. By character tables, FreeFont and TeX Gyre hold no character that other shipped fonts lack. Gelasio keeps Georgia's line widths exactly; Liberation does the same for Arial, Times New Roman and Courier New. Writing the report and the draft question.
- 2026-12-31T11:55Z Draft report and draft owner question are ready for the coordinator. Recommendation: remove GNU FreeFont and the Noto UI variants; add Gelasio, one serif, one sans, a low-vision sans and one more code font (about 21 MB smaller on disk, 8 MB compressed). Sizes in real image layers are still for OS to confirm.
- 2026-12-31T11:55Z checked: Audit all fonts currently shipped on the Rouge image (os/docs/fonts.md) with their sizes, roles, and licenses
- 2026-12-31T11:55Z checked: Research open-source (OFL/Apache) font families covering web/office metric compatibility, serif/sans writing families, optional extra monospace coding fonts, math/symbols, and world scripts
- 2026-12-31T11:56Z The research is read: what the image has today is measured, one gap is real (documents that ask for Georgia lay out differently), and three options are worked out. Next: a page that shows the candidate fonts side by side, and OS confirms what can be left out of the image. Then the question goes to the owner.
- 2026-12-31T12:00Z Built a specimen page for the choice (checked in light and dark, wide and narrow; every sample drawn in its own font). Taken over OS's findings: dropping FreeFont frees no space, so there are two options, not three. Balanced: about 10 MB smaller on disk and 2.6 MB less compressed, if the line-height check for the Noto UI fonts passes. Draft question read by a cold reader and tightened. Not published.
- 2026-12-31T12:01Z preview: page Fonts side by side
- 2026-12-31T12:01Z asked: Which fonts should come with the system? The page on this task shows them side by side: Open Page. You asked for options for the default fonts. The system font and Commit Mono for code stay as they are in both. What both options bring: - Documents and web pages that ask for Georgia keep the line breaks their author saw. Georgia itself may not be shipped, so a font of the same widths stands in. Today the text runs wider and breaks elsewhere. - Fonts to write and make slides with, one for people with low vision, and at least one more for code. I would take Balanced: one good font for each purpose, a short font menu, and probably a smaller system than today. More fonts can be installed by whoever wants them. What it costs, either way: every computer fetches its fonts once more, about 98 MB. So this should come in the same update as Commit Mono. One thing is still being checked: whether 11 extra Noto fonts for Arabic and Indian scripts can go without lines of text getting taller. The sizes below count on it. If they must stay, Balanced makes the system 4 MB bigger than today, and Creator 18 MB. You can swap single fonts in your answer, for example "Balanced, with Literata in place of Source Serif". (1: Balanced: Source Serif 4 and Source Sans 3 for writing, Atkinson Hyperlegible Next for low vision, JetBrains Mono for code; 13 names in our font menu, 12 today; the system gets 10 MB smaller; 2: Creator: all of Balanced, plus Literata, EB Garamond, IBM Plex (Sans, Serif, Mono), Jost, Open Sans, Geist Mono, Source Code Pro, Fira Code and STIX Two for formulas; 24 names; the system gets 4 MB bigger)
- 2026-12-31T12:01Z checked: Coordinate with OS on compressed/uncompressed image size cost and licensing (D477)
- 2026-12-31T12:01Z assigned: kit-coordinator
- 2026-12-31T12:02Z OS measured on the image (2026-12-31):
  - The 11 Noto UI families are never picked for Arabic or Indian text today, so programs that ask the system for a font draw the same without them.
  - GNU FreeFont is picked today: for Malayalam always, and in some cases for Devanagari, Bengali, Tamil, Gujarati, Gurmukhi, Sinhala and Urdu. Without it that text is drawn in Noto, which is what our settings mean. So removing it changes text, for the better, and is not only a tidier font menu.
