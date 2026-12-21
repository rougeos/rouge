---
id: T251
title: Fonts on our image: fallback in kit apps for every script, and the fontconfig defaults the image ships
status: in-progress
owner: framework agent
area: kit
created: 2026-12-19
updated: 2026-12-21T23:14Z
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
