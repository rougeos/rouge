---
id: T3022
title: Typography: compare Open Mono completeness and preview against Commit Mono
status: done
owner: t3022-open-mono
area: kit
created: 2027-01-01
updated: 2027-01-01T21:37Z
preview: canvas kit/t2870-mono-fonts: Commit Mono and Open Mono; Commit Mono and Open Mono side by side; Monospace fonts; Monospace fonts side by side; Monospace fallback fonts; Monospace fallback fonts side by side
priority: high
---

## Goal

Evaluate Open Mono (https://openmono.com/) against our chosen monospace font (Commit Mono, D492 / T2870) and add it to the monospace comparison preview.

Owner (2027-01-01): "Did we consider this when we compared fonts? https://openmono.com/ Can I get a completeness record vs our choice + add it to the compare preview."

- Check Open Mono's license (confirm shippability), available weights/italics/variable axes, metrics vs Inter (x-height, cap-height, advance width, vertical alignment), and ligature behavior (ligatures off).
- Produce a clear glyph & Unicode completeness record comparing Open Mono directly against Commit Mono (and our fallback chain Commit Mono -> Noto Sans Mono -> DejaVu Sans Mono): total glyphs, Unicode block/script coverage (Latin Extended, Greek, Cyrillic, Math, Box Drawing, Block Elements, Geometric Shapes, Arrows, Powerline/Nerd/terminal prompt symbols like ✓ ✔ ✗ ✘ ❯ ➜ ⌘ ● ▲), and any missing characters.
- Add Open Mono to the monospace comparison preview (building on T2870's kit/t2870-mono-fonts compare views: in-place switcher + side-by-side light/dark cards at 11-14 pt in terminal, code, and inline-with-Inter contexts), attach the task preview pointer (tools/task preview), and post the completeness record + preview iteration in the task thread for the owner.

## Thread

- 2027-01-01T10:17Z agent, iteration 1: No, we had not considered Open Mono. It is in the comparison now: press Open Preview, "Commit Mono and Open Mono" switches in place, and "side by side" shows both, light and dark.
  - It is free to ship (SIL Open Font License 1.1).
  - Where Open Mono is better:
  - 3,527 characters against 1,175. Russian, old Greek and Vietnamese are its own; today Noto Sans Mono draws them behind Commit Mono.
  - Its italic has letter shapes of its own. Commit Mono's is the upright, slanted. (I told you that Commit Mono has a real italic. That was wrong.)
  - It has the ❯ of prompts. Of 65 signs that command-line tools use, its chain of fonts lacks 3, today's lacks 7.
  - Where Commit Mono is better:
  - Every sign is one column wide. In Open Mono 341 signs are two columns wide, → ● ▶ ■ ⌘ among them, 33 of those 65. In Terminal they run into the next letter: look at "● Read" in the preview.
  - It has the dotted spinners of command-line tools (braille). Open Mono, Noto and DejaVu have none of them.
  - It has ✓ ✔ ✗ ✕. Open Mono borrows them from DejaVu.
  - It is nearer to Inter in height: small letters 99%, capitals 96%. Open Mono has 95% for both.
  - It is one file of 0.3 MB, against eight files and 10 MB.
  - Letters and figures are equally wide in both, so no layout would move. The steps between weights are nearly the same.
  - My pick: keep Commit Mono. The wide arrows and dots are a real fault in a terminal, and what Commit Mono lacks is already drawn by the fonts behind it. Open Mono would be the choice if Russian and English in one design, and the italic, matter more to you.
  - Your turn: keep Commit Mono, or switch?
- 2027-01-01T21:37Z owner: No change. I prefer the one we already have.
- 2027-01-01T21:37Z agent, state: Commit Mono stays

## Done when

- [x] Open Mono license, weights/italics, metrics vs Inter, and complete glyph/Unicode coverage table compared directly against Commit Mono (and fallback chain) are posted in the task
- [x] Open Mono is added to the monospace compare preview (both in-place switcher and side-by-side views) with Open Preview wired via tools/task preview for the owner to compare

## Log

- 2027-01-01T10:09Z Begun. Read on the font's page: the license is the SIL Open Font License, and the font is built on Iosevka. Everything else is measured from its files, beside Commit Mono and the two fonts behind it.
- 2027-01-01T10:09Z started: Delegated agent started: fetch the release's files, measure them beside Commit Mono and the two fonts behind it, add the comparison to the preview.
- 2027-01-01T10:12Z Release v1.002 fetched (the plain, Normal-width TTFs; digest matches the one the release states). License read in the file: SIL OFL 1.1, no reserved font name.
  - Measured with fontTools beside Commit Mono (the file main ships), Noto Sans Mono 2.014 and DejaVu 2.37; the preview comparison is being added.
- 2027-01-01T10:14Z preview: canvas kit/t2870-mono-fonts: Commit Mono and Open Mono; Commit Mono and Open Mono side by side; Monospace fonts; Monospace fonts side by side; Monospace fallback fonts; Monospace fallback fonts side by side
- 2027-01-01T10:15Z Coverage, measured from the files (Commit Mono as main ships it; Noto Sans Mono 2.014 and DejaVu Sans Mono 2.37 as on the image; Unicode 17; C>N>D = today's order, O>N>D = Open Mono in Commit's place). Each block: how many of its assigned characters are there (format and control characters not counted).
  - | | Commit | Open | Noto | DejaVu | C>N>D | O>N>D |
  - | --- | --- | --- | --- | --- | --- | --- |
  - | characters | 1175 | 3527 | 3490 | 3322 | 4899 | 4880 |
  - | glyphs | 1932 | 5378 | 3920 | 3377 | - | - |
  - | Latin-1 (190) | 190 | 190 | 190 | 190 | 190 | 190 |
  - | Latin Ext-A (128) | 128 | 128 | 128 | 128 | 128 | 128 |
  - | Latin Ext-B (208) | 12 | 208 | 208 | 180 | 208 | 208 |
  - | Latin Ext Additional (256) | 8 | 256 | 256 | 182 | 256 | 256 |
  - | IPA (96) | 0 | 96 | 96 | 96 | 96 | 96 |
  - | Greek (135) | 72 | 121 | 121 | 116 | 121 | 121 |
  - | Greek Extended (233) | 0 | 233 | 233 | 233 | 233 | 233 |
  - | Cyrillic+Supplement (304) | 0 | 304 | 304 | 186 | 304 | 304 |
  - | Armenian (91) | 0 | 91 | 0 | 86 | 86 | 91 |
  - | General Punctuation (86) | 28 | 86 | 86 | 54 | 86 | 86 |
  - | Currency (34) | 4 | 27 | 33 | 26 | 33 | 33 |
  - | Arrows (112) | 16 | 112 | 23 | 112 | 112 | 112 |
  - | Math Operators (256) | 63 | 256 | 104 | 178 | 184 | 256 |
  - | Misc Technical (256) | 35 | 215 | 118 | 136 | 162 | 226 |
  - | Box Drawing (128) | 127 | 128 | 128 | 128 | 128 | 128 |
  - | Block Elements (32) | 32 | 32 | 32 | 32 | 32 | 32 |
  - | Geometric Shapes (96) | 62 | 96 | 96 | 96 | 96 | 96 |
  - | Misc Symbols (256) | 1 | 6 | 3 | 149 | 149 | 150 |
  - | Dingbats (192) | 5 | 12 | 4 | 144 | 144 | 145 |
  - | Braille (256) | 256 | 0 | 0 | 0 | 256 | 0 |
  - | Powerline E0A0-E0D4 (53) | 7 | 4 | 0 | 0 | 7 | 4 |
  - | Legacy Computing (250) | 0 | 0 | 0 | 0 | 0 | 0 |
- 2027-01-01T10:15Z Common letters by language, and the 65 signs.
  - | Russian | lacks 66/66 | all | all | all | all | all |
  - | Ukrainian | lacks 66/66 | all | all | all | all | all |
  - | Bulgarian | lacks 60/60 | all | all | all | all | all |
  - | Serbian | lacks 60/60 | all | all | all | all | all |
  - | Greek | all | all | all | all | all | all |
  - | Vietnamese | lacks 92/186 | all | all | lacks 46/186 | all | all |
  - | Polish | all | all | all | all | all | all |
  - | Czech | all | all | all | all | all | all |
  - | Turkish | all | all | all | all | all | all |
  - The 65 signs of T2870 (found in the session that counted them, written down here): ❯❮✘✔✓✗✖✕➜➤➔→←↑↓↔⇒⏎⌘⌥⌃⇧⎿⏺⏵⏸●○◉◯◆◇■□▪▲▶▼◀★☆⚡⚠ℹ…•·✨✻✽✶✳✢⧉☰☑☐☒λ∴⟩⟨⎇⋮⋯
  - Lacking, by font or order:
  - Commit 28 ❯ ❮ ✘ ✖ ➤ ➔ ⌃ ⎿ ⏺ ⏵ ⏸ ☆ ⚡ ⚠ ℹ ✨ ✻ ✽ ✶ ✳ ✢ ⧉ ☰ ☑ ☐ ☒ ⟩ ⟨
  - Open 20 ✘ ✔ ✓ ✗ ✖ ✕ ➤ ★ ☆ ⚠ ✨ ✻ ✽ ✳ ✢ ⧉ ☑ ☐ ☒ ⎇
  - Noto 37 ❯ ❮ ✘ ✔ ✓ ✗ ✖ ✕ ➜ ➤ ➔ ⏎ ⌘ ⌥ ⌃ ⇧ ⎿ ⏺ ⏵ ⏸ ★ ☆ ⚡ ⚠ ✨ ✻ ✽ ✳ ✢ ⧉ ☰ ☑ ☐ ☒ ⎇ ⋮ ⋯
  - DejaVu 10 ⎿ ⏺ ⏵ ⏸ ℹ ✨ ⧉ ☰ ⎇ ⋮
  - C>N>D 7 ⎿ ⏺ ⏵ ⏸ ✨ ⧉ ☰
  - O>N>D 3 ✨ ⧉ ⎇
- 2027-01-01T10:15Z Metrics, against Inter (x 0.546, capitals 0.728 of the size); advance, line and baseline from the files. Baseline: + is lower than Inter's at 13 pt in an equal line.
  - Commit Mono: small 99%, capitals 96%, advance 0.600, baseline 0.18 pt higher, own line 1.10, upright table line 1.70 of the size.
  - Open Mono: small 95%, capitals 95%, advance 0.600, baseline 0.11 pt lower, own line 1.25, upright table line 1.25 (a row is 1.35).
  - Noto Sans Mono: 98%, 98%, 0.600, 0.31 pt lower, own line 1.36, table line 1.23. DejaVu: 100%, 100%, 0.602, 0.23 pt higher, 1.16, 1.19.
  - Stems of H, Regular Medium SemiBold Bold, thousandths: Commit 87 100 112 125; Open 83 96 107 119 (both bold/regular 1.43); Noto 90 106 125 145.
  - Italic: Commit Mono's ital axis is a pure 9.5 degree slant of the upright (every letter tried fits within 1 unit), so it is not a true italic, unlike what T2870's thread said. Open Mono's italic has its own a, b, e, g.
  - Size: Open Mono's 4 uprights and 4 italics are 10,112,288 bytes; Commit Mono is one file of 280,548 bytes.
  - Ligatures: Open Mono draws them through calt, on by default (it has no liga or clig); they are off with calt, and the preview sets calt and liga off and draws none.
- 2027-01-01T10:15Z Preview on kit/t2870-mono-fonts (9161f8a104 and the notices commit after it, signed, pushed): two new entries, Commit Mono and Open Mono (in place and side by side), and Open Mono in the two older ones; Open Preview set. Looked at off screen, light and dark; the pictures are the same byte for byte when the run is given the font list as the Tasks app hands it on, and differ when the repair of it is taken out. Nothing posted in the thread: the coordinator looks first.
- 2027-01-01T10:17Z The coordinator looked at every picture of the new pair, and measured one thing more from the files: how many columns a sign takes.
  - Open Mono: 341 characters are two columns wide, 33 of the 65 signs among them (➜ ➔ → ← ↑ ↓ ↔ ⇒ ⏎ ⌘ ⌥ ⌃ ⇧ ⏺ ⏵ ⏸ ● ○ ◉ ◯ ◆ ◇ ■ □ ▪ ▲ ▶ ▼ ◀ … ✶ ⋮ ⋯).
  - Commit Mono and DejaVu Sans Mono: none. Noto Sans Mono: 252 wide, 7 of the 65 (⇒ ◯ ◆ ◇ ▶ ◀ ✶).
  - Letters and figures are one column in all four.
- 2027-01-01T10:17Z checked: Open Mono license, weights/italics, metrics vs Inter, and complete glyph/Unicode coverage table compared directly against Commit Mono (and fallback chain) are posted in the task
- 2027-01-01T10:17Z checked: Open Mono is added to the monospace compare preview (both in-place switcher and side-by-side views) with Open Preview wired via tools/task preview for the owner to compare
- 2027-01-01T19:30Z priority: high
- 2027-01-01T21:37Z The owner, in the thread, 2027-01-01T21:37Z: “No change. I prefer the one we already have.”
- 2027-01-01T21:37Z done

## Result

Commit Mono stays our monospace font (D492). Open Mono was compared and not taken: 341 of its signs, arrows and dots among them, are two columns wide and run into the next letter in a terminal. The owner saw both and prefers the one we have.
