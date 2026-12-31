---
id: T2870
title: Typography — Compare monospace font candidates (Fira Code, JetBrains Mono, and open alternatives)
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T10:48Z
waiting: the owner
preview: canvas kit/t2870-mono-fonts: Monospace fonts; Monospace fonts side by side
priority: high
---

## Goal

Set up a focused Open Preview comparison of monospace font candidates so the owner can choose the system monospace font (currently Fira Code with ligatures off, chosen 'for now' in D62).

Owner, 2026-12-30:

Can we setup a comparison of fira code and jetbrains mono so that I can make a call? I'm having second thoughts. And feel free to include other open fonts.

Include Fira Code (current baseline), JetBrains Mono, and a curated set of strong open-source (SIL OFL 1.1 / Apache-2.0) monospace fonts such as Geist Mono, IBM Plex Mono, Commit Mono, and Monaspace Neon (all with ligatures off by default, regular + medium/semibold/bold weights).

Show realistic contexts in both light and dark mode, with both an in-place font switcher (to feel height, weight, and width differences directly) and side-by-side comparison cards:
- Terminal view at 11 pt and 12 pt (shell prompt, git status, compiler output, box-drawing/alignment, 0O1lI disambiguation)
- Code blocks at 12 pt and 13 pt (Rust and TypeScript snippets with dense punctuation and numbers)
- Inline monospace mixed inside ordinary Inter sentences at 11, 13, and 14 pt on the same baseline (connecting directly to T2864)

Keep candidate font files on the preview branch only until the owner decides; if the owner picks a new font, track updating kit/fonts/files/, D62/D97/D98, fontconfig, and web/ separately or as the follow-up step.

## Thread

- 2026-12-31T05:52Z agent, iteration 1: Six monospace fonts to compare, ligatures off in all. "Monospace fonts" switches between them in place; "Monospace fonts side by side" shows all six at once, light above and dark below.
  - All six are free to ship (SIL OFL 1.1). The two percentages are the height of small letters and of capitals against Inter.
  - Fira Code (today): 99%, 97%. A little wide. Clear steps between weights. No italic. Lacks ✔ ✗ ❯ ➜.
  - JetBrains Mono: 101%, 100%. Has an italic. Its weights are close together: medium looks almost like regular, and bold is lighter than Fira's. Lacks ✔ ✘.
  - Geist Mono: 97%, 98%. Has an italic. Lacks ✓ ✔ ✗ ❯ ➜ ⌘, which are then borrowed from another font.
  - IBM Plex Mono: 95%, 96%. Has an italic. Clear steps between weights. Lacks the most symbols, ● ▲ ✔ ❯ ➜ ⌘ among them.
  - Commit Mono: 99%, 96%. Has an italic. The most complete symbols; lacks ❯ ✘ and one box character.
  - Monaspace Neon: 92%, 100%. The widest, with the smallest small letters. Can slant. Lacks ➜ ⌘.
  - In the terminal, upright table lines break slightly between rows with most of these, Fira included. That is ours to repair whichever you choose.
  - Italics are not loaded in this preview.
  - My pick is JetBrains Mono: beside Inter its letters are almost exactly the same height, it has an italic, and its table lines join best. What it costs is the faint medium and semibold.
  - Your turn: which font, or which two or three to look at closer?
- 2026-12-31T10:19Z owner: I don't think the non Fira Code preview work. A problem with not shipping the font file or something?
- 2026-12-31T10:21Z agent, state: Looking at why the other fonts do not show
- 2026-12-31T10:24Z agent, iteration 2: You were right: the preview drew only Fira Code, and Inter in place of the five others. The files were there, but the window took over the font list of the Tasks app that opened it. That is repaired; please close the preview if it is still open and press Open Preview again.
  - Now each of the six is drawn in its own letters. I compared pictures with and without the fault, and they match what you saw and what you should see.
  - "Monospace fonts side by side" is the quickest look: all six at once.
  - My pick is still JetBrains Mono, for the reasons above.
  - Your turn: which font, or which two or three to look at closer?
- 2026-12-31T10:46Z owner: Does Jetbrains Mono have the same line heights as Inter? Or I guess we define that?
- 2026-12-31T10:47Z owner: I'm surprises that geist mono doesn't have gapless tables. Is that a line height issue?
- 2026-12-31T10:48Z agent: Both are about line height, and we define it.
  - JetBrains Mono against Inter: by its own file it would like taller lines (1.32 times its size, Inter 1.21, Fira Code 1.23). But we never use that number: text in apps has the line height of our text styles, and Terminal has 1.35 for every font. So changing the font moves no layout.
  - What does show is where the letters sit in their line. JetBrains Mono sits almost exactly as Inter does. Fira Code sits about 0.7 points higher at 13 points.
  - Geist's tables: yes, that is line height. Its upright table line is 1.31 times the font's size, and our rows are 1.35, so a small gap is left between two rows. IBM Plex (1.30) and Monaspace (1.26) have the same gap. JetBrains (1.52), Fira (1.54) and Commit (1.70) are longer than the row, so they join.
  - The right repair is for Terminal to draw table lines and blocks itself, exactly as tall as the row. Then they join in every font. I start on that now, so please do not let the tables decide.
  - Your turn: which font?

## Done when

- [x] Publish a focused Open Preview canvas entry comparing Fira Code, JetBrains Mono, and curated open-source monospace alternatives in Terminal, code, and inline-with-Inter contexts (light and dark, in-place toggle + side-by-side).
- [x] Note each candidate's license, x-height / cap-height match against Inter, weight/italic coverage, and box-drawing / symbol coverage in the thread.
- [ ] Record the owner's font choice and update D62 (and follow-up rollout tasks if switching from Fira Code).

## Log

- 2026-12-31T05:29Z started: Started. The renderer draws one monospace family for a whole app today; the preview branch gets a small change so that several stand side by side. The candidates' files stay on that branch.
- 2026-12-31T05:32Z Fonts fetched from each project (all SIL OFL 1.1); preview-only change lets a style name its monospace family, pushed. Mac module being built.
- 2026-12-31T05:41Z Both canvas entries draw off screen with all six fonts. Found the terminal grid drew ligatures for a named family; fixed on the preview branch, module rebuilding.
- 2026-12-31T05:50Z preview: canvas kit/t2870-mono-fonts: Monospace fonts; Monospace fonts side by side
- 2026-12-31T05:50Z Canvas pushed; preview set and opens with no compile. Both entries looked at off screen, light and dark, all six fonts. Thread text handed to the coordinator.
- 2026-12-31T05:52Z assigned: kit-coordinator
- 2026-12-31T05:52Z checked: Publish a focused Open Preview canvas entry comparing Fira Code, JetBrains Mono, and curated open-source monospace alternatives in Terminal, code, and inline-with-Inter contexts (light and dark, in-place toggle + side-by-side).
- 2026-12-31T05:52Z checked: Note each candidate's license, x-height / cap-height match against Inter, weight/italic coverage, and box-drawing / symbol coverage in the thread.
- 2026-12-31T10:11Z priority: high
- 2026-12-31T10:24Z The owner: 'I don't think the non Fira Code preview work. A problem with not shipping the font file or something?' (2026-12-31). Cause: a preview opened from the Tasks app inherits that app's own font list, which holds only Fira Code, so the other five were drawn as Inter. Repaired in the script that opens previews, on main; shown off screen with and without the fault. The coordinator's earlier look was not through the app, so it missed this.
