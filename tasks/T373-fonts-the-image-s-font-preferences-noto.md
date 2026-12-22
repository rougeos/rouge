---
id: T373
title: Fonts: the image's font preferences (Noto, the Han variant by language)
status: in-progress
owner: coordinator
area: os
created: 2026-12-22
updated: 2026-12-22T00:37Z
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
- 2026-12-22T00:33Z Test first: F1 (integrity, memory group) and its guest script pushed on base/fonts (a827f9d5) with [integrity:F1], to see it fail on main's image.
  - Tried on main's dev image in a VM (run 50915238670): 31 of 43 fc-match cases differ from the file's intent (DejaVu for the generics, the Korean Han variant for ja/zh, DejaVu/FreeSerif for Arabic, Hebrew, Thai).
- 2026-12-22T00:37Z Built: rouge/fonts.bst (file at /usr/share/fontconfig/conf.avail/52-rouge-fonts.conf, link in /etc/fonts/conf.d), listed in rouge/system.bst, so in rouge, rouge-test and rouge-nvidia. Not pushed yet: waiting for the test-first run.
  - bst show of every image, kernel rouge: 0 of 752 (aarch64) and 0 of 754 (x86_64) freedesktop-sdk keys move; ours: 15 and 20 change (system, initramfs, firmware, initial-scripts, the oci stacks), one new.
  - Two corrections to the file, both proven on the VM: number 50 to 52 (at 50 a person's or local.conf's strongly bound preference lost to ours; at 52 it wins), and rules for bare zh (with no family it gave the Korean variant).
- 2026-12-22T00:37Z Found on main's image: every font cache in /usr/lib/fontconfig/cache is stale. fontconfig's integration builds them with the font folders at time 0; the image keeps them at SOURCE_DATE_EPOCH.
  - So each program's first fontconfig call rebuilds all 11 folders into the user's cache: about 1 to 1.4 s and 1.4 MB per user (measured on the dev image), at every start where that folder is in memory.
  - Fix on the branch: the image step rebuilds the caches against the image's folder times (include/oci-image.yml; fc-cache from rouge/oci-tools.bst). Shown on the VM: caches built that way make a first call write nothing.
