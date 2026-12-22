---
id: T373
title: Fonts: the image's font preferences (Noto, the Han variant by language)
status: in-progress
owner: coordinator
area: os
created: 2026-12-22
updated: 2026-12-22T00:11Z
---

## Goal

The image has font preferences of its own, so that every program gets the right font for a script and a language.

Today the image has the fonts and no preferences. Measured on main's dev image by the desktop side (T251): fc-match gives DejaVu Sans for sans-serif, the Korean variant of Noto Sans CJK for every Han language (Japanese and Chinese included), FreeSerif for Thai; Arabic and Hebrew are drawn in DejaVu Sans.

The desktop side proposed the file (a fontconfig file for /etc/fonts/conf.d, numbered 50): Noto for sans-serif, serif, monospace and emoji, with Arabic, Hebrew, Thai and Devanagari following; the Han variant chosen by the text's language (Japanese, Korean, Simplified, Traditional, Hong Kong), Simplified when no language is given. It was tried on the dev image's VM through a copy of the configuration, nothing installed.

One line of it is open and is the owner's, asked by the desktop coordinator: whether system-ui is Inter first. The file ships with the line as proposed; while Inter is not in a folder fontconfig reads, system-ui gives Noto Sans either way.

Apps on our framework are not fixed by this file (their renderer's fallback goes around fontconfig); that is the desktop's T371.

## Done when

- [ ] The file is in the image through an element of ours, in /etc/fonts/conf.d or the image's own equivalent, and nothing of freedesktop-sdk is patched
- [ ] A test in the VM suite asks fc-match for each generic family and for ja, ko, zh-cn, zh-tw, zh-hk, bare zh, ar, he, th and hi, and fails on main's image without the file
- [ ] Merged on a full run

## Log

- 2026-12-22T00:09Z started
- 2026-12-22T00:11Z Worktree build/worktrees/fonts on base/fonts from origin/main e4cbcf24. Read the proposed file (sha256 c7d9d495) and the desktop side's probe reports.
