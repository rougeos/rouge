---
id: T2934
title: Monospace font: Commit Mono takes the place of Fira Code
status: in-progress
owner: t2870-commit-mono
area: kit
created: 2026-12-31
updated: 2026-12-31T12:28Z
parent: T2870
---

## Goal

The owner, 2026-12-31, after comparing six fonts (T2870):

"Let's do Commit Mono."

And on the fonts behind it, for the Cyrillic letters and the signs that it lacks:

"Ok. Go for Commit Mono > Noto > DejaVu."

So: Commit Mono, then Noto Sans Mono, then DejaVu Sans Mono (D492).

## Done when

- [ ] Terminal, code and every other monospace text is drawn in Commit Mono, in the kit, on the image, on the website and in other toolkits' apps, with ligatures off and its own italic
- [ ] Cyrillic and the signs it lacks come from Noto Sans Mono, and what that lacks too, such as ❯, from DejaVu Sans Mono, in every app and on the image; columns stay straight, and each file is opened only when such a character is drawn
- [ ] Fira Code is in no place any more, its file and license text included
- [ ] The font files' sources, versions, checksums and licenses are in kit/fonts/README.md and in the notices
- [ ] Pictures of Terminal, a code view and inline code are looked at, light and dark, in regular, medium, semibold, bold and italic

## Log

- 2026-12-31T10:59Z started
- 2026-12-31T11:04Z blocked: Waits for the owner's choice of the font behind Commit Mono (T2870). JetBrains Mono was the coordinator's choice, not the owner's.
- 2026-12-31T11:04Z paused until the owner has picked the fallback. What is done so far is on kit/t2934-commit-mono, unfinished and not built; the fallback's files are left out of it.
- 2026-12-31T11:05Z reworded the goal; it was:
  - The owner, 2026-12-31, after comparing six fonts (T2870):
  - "Let's do Commit Mono."
  - It has no Cyrillic letters, and lacks a few signs, such as the ❯ of many prompts. Those come from JetBrains Mono, whose letters are exactly as wide.
- 2026-12-31T11:05Z reworded item 2 of 'Done when'; it was: Cyrillic and the signs it lacks, such as ❯, are drawn from JetBrains Mono at the same width, so that columns stay straight, and that file is opened only when such a character is drawn
- 2026-12-31T11:05Z reworded item 3 of 'Done when'; it was: Fira Code is in no place any more, its file and license text included
- 2026-12-31T11:46Z unblocked
- 2026-12-31T11:46Z reworded the goal; it was:
  - The owner, 2026-12-31, after comparing six fonts (T2870):
  - "Let's do Commit Mono."
  - It has no Cyrillic letters, and lacks a few signs, such as the ❯ of many prompts. Which font draws those is the owner's to choose, from the second comparison in T2870. This task waits for that.
- 2026-12-31T11:46Z reworded item 2 of 'Done when'; it was: Cyrillic and the signs it lacks, such as ❯, are drawn from the font that the owner chooses for them, columns stay straight, and that file is opened only when such a character is drawn
- 2026-12-31T11:46Z reworded item 3 of 'Done when'; it was: Fira Code is in no place any more, its file and license text included, unless the owner chooses it for the characters that Commit Mono lacks
- 2026-12-31T11:46Z The order is chosen, the work goes on. Also to look at on the image: which font draws the seven signs that none of the three has (⎿ ⏺ ⏵ ⏸ ✨ ⧉ ☰).
- 2026-12-31T11:47Z Going on: the owner chose Commit Mono, then Noto Sans Mono, then DejaVu Sans Mono (D492). Merging kit/joint-86 first, then planning.
- 2026-12-31T11:50Z Pushed to kit/t2934-commit-mono: the fill font is dropped; monospace text names Commit Mono, Noto Sans Mono, DejaVu Sans Mono; the two fonts behind are the image's own, with copies for Mac development only and a check that Linux gets none; website and toolkit font names updated; a check of which font files an app holds is added to the image-fonts run. Full kit checks running.
- 2026-12-31T12:04Z Measured while the checks run:
  - Off-screen stills of Terminal, code view and inline code in regular to bold and italic, light and dark: all scripts draw and columns stay straight.
  - Image fonts with the new preference lines: monospace gives Commit Mono, then Noto Sans Mono, then DejaVu Sans Mono.
  - A full Chromium on those rules: a page that asks only for monospace takes Commit Mono, but draws Cyrillic in a serif font, not in Noto. A page naming all three is right. Told the coordinator.
  - The kit run fails on an unused import in swipe.rs from the base branch, not from this work.
- 2026-12-31T12:09Z Web pages, measured: Firefox follows the order Commit Mono, Noto, DejaVu. A Chromium outside a sandbox draws Cyrillic in a serif font where a page asks only for monospace; no such browser is shipped.
  - Browsers from Flatpak use their own runtime's rules, so nothing changes for them.
- 2026-12-31T12:26Z First full run (3cc7bf5948): only debug check, one image-fonts check of mine and Files' start check failed.
  - The image-fonts check now watches which font files the app opens; it could not see them in the process mappings.
  - The debug check's unused import is fixed on the base branch, merged.
  - Files' start check fails in code this branch does not touch.
  - Pushed again, with the Fira Code removal as its own commit.
- 2026-12-31T12:28Z Handing over at 5c7e05f20f on kit/t2934-commit-mono: built and pushed; run 52964437409 not yet read; Files' start check is red from the base; the image's lines and the merge of the newer base are left.
