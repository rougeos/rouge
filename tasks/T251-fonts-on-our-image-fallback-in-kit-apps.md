---
id: T251
title: Fonts on our image: fallback in kit apps for every script, and the fontconfig defaults the image ships
status: in-progress
owner: framework agent
area: kit
created: 2026-12-19
updated: 2026-12-21T23:33Z
---

## Goal

The base system's image now carries Noto, Noto CJK and Noto emoji fonts (its T231), but no font preferences: 'sans' still resolves to DejaVu Sans, Japanese, Chinese and Korean all resolve to the Korean variant, and Arabic and Hebrew fall back to DejaVu.

The desktop's look decides the defaults (D62: Inter for the interface, Fira Code for code); the image carries the file.

Two parts:
- find out how the framework's renderer picks a fallback font on Linux for a script our bundled fonts lack (whether it reads fontconfig at all, and in what order), so that text in every script draws in our apps on our image;
- and write the fontconfig defaults for the image (the generic families, per-language variants for Han, Arabic, Hebrew and the rest of Noto's coverage, emoji), to hand to the base system's coordinator as a file its element installs.

## Done when

- [ ] Written down with evidence: how a kit app picks fallback fonts on Linux today, and a picture from our image of a line in Japanese, Simplified and Traditional Chinese, Korean, Arabic, Hebrew, Thai, Devanagari and emoji drawn by a kit app, each in the intended font.
- [ ] A fontconfig defaults file agreed with the base system's coordinator and installed by its element;
  - fc-match gives the intended family for sans-serif, serif, monospace, system-ui, emoji and each language above.
- [ ] Open choices put to the owner if any (the Han variant when no language is known; the emoji set, which has its own task).

## Log

- 2026-12-19T08:20Z assigned: kit coordinator
- 2026-12-21T23:14Z assigned: framework agent
- 2026-12-21T23:14Z started
- 2026-12-21T23:19Z Started on kit/t251-fonts (from main 65bcf9e1). Reading the renderer at main's pin 922c13dc, and fontique 0.12.0 under it. - How a kit app finds a fallback on Linux: rune-text asks fontique's fontconfig backend, in process (libfontconfig dlopened, fontconfig's own cache). It runs no fc-match and walks no font folder. - For a script it lacks, the pattern is the script's sample characters as a charset, plus the language when one is known, through FcConfigSubstitute then FcFontMatch. FcDefaultSubstitute is not called. The answer is the first family fontconfig names; the renderer takes up to two families and loads every face of each. - Kit sets no language, so Han text with no kana or Hangul is treated as zh-CN, and kana as ja, Hangul as ko. - Hebrew, Arabic, Devanagari, Bengali and Thai each go through that script lookup; CJK through its own; emoji through fontconfig's emoji family; anything else through the per-character lookup after the symbol families. - Face choice: CSS matching (parley), so text asking for more than 500 takes the next heavier face first. The nearest-weight correction exists only on Windows at this pin. - T356's option changes when, not what: the same lookup runs in the frame instead of on a background thread. - On the dev image (the image agent's reading, fontconfig 2.18.4): sans-serif is DejaVu Sans; :lang=he and :lang=ar are DejaVu Sans; :lang=th is FreeSerif; ja, zh-cn, zh-tw, zh-hk and ko all give Noto Sans CJK KR. - freedesktop-sdk installs Noto's hinted TTFs without the Semi*, Extra* and Condensed files: Noto Sans Hebrew has Thin, Light, Regular, Medium, Bold and Black, and no SemiBold. DejaVu Sans has Book and Bold. - Next: a probe that names the face of each line from pictures, renderer-independent, so that it can be re-run at the port's pin.
- 2026-12-21T23:33Z The probe is on kit/t251-fonts (c2791299): kit/tests/tools/font-probe/ and packages/components/test/app/fontProbe.tsx. - It draws one line a script at 400, 500 and 600, then draws the app again with each candidate face (renamed, alone) as the interface font; a line's face is the one whose pixels are the same. - It reruns at any pin in one command: kit/tests/tools/remote run BRANCH -- 'crates/node-host/build-addon.sh >/dev/null && tests/tools/font-probe/run.sh'. In the kit box (Fedora fonts, main's pin 922c13dc), 21 of 27 lines named, every one by identical pixels: - Japanese, Simplified and Traditional Chinese, Korean: Noto Sans CJK, Regular at 400, Medium at 500, Bold at 600. - Arabic and Hebrew: DejaVu Sans Book at 400 and 500, DejaVu Sans Bold at 600. Intended: Noto Sans Arabic and Noto Sans Hebrew. This is the bold Hebrew of T042: a 600 request in a family with only 400 and 700 takes 700. - Thai and Devanagari: boxes; the box has no font for them. - Emoji: Noto Color Emoji. - Han with no language is drawn in none of the Japanese, Traditional or Korean forms (the same characters beside kana, bopomofo, Hangul): Simplified forms, the renderer's zh-CN rule. The CJK faces tie because the language picks the forms (locl), not the face. Next: the same probe on main's dev image, by the image agent in its kit VM.
