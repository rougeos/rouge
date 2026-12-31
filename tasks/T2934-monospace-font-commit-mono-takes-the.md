---
id: T2934
title: Monospace font: Commit Mono takes the place of Fira Code
status: in-progress
owner: t2870-commit-mono
area: kit
created: 2026-12-31
updated: 2026-12-31T11:05Z
blocked: Waits for the owner's choice of the font behind Commit Mono (T2870). JetBrains Mono was the coordinator's choice, not the owner's.
parent: T2870
---

## Goal

The owner, 2026-12-31, after comparing six fonts (T2870):

"Let's do Commit Mono."

It has no Cyrillic letters, and lacks a few signs, such as the ❯ of many prompts. Which font draws those is the owner's to choose, from the second comparison in T2870. This task waits for that.

## Done when

- [ ] Terminal, code and every other monospace text is drawn in Commit Mono, in the kit, on the image, on the website and in other toolkits' apps, with ligatures off and its own italic
- [ ] Cyrillic and the signs it lacks, such as ❯, are drawn from the font that the owner chooses for them, columns stay straight, and that file is opened only when such a character is drawn
- [ ] Fira Code is in no place any more, its file and license text included, unless the owner chooses it for the characters that Commit Mono lacks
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
