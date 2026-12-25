---
id: T1564
title: Image: the desktop's nineteenth build
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-25
updated: 2026-12-25T22:35Z
---

## Goal

The image carries the desktop from Kit's commit b7b9d52fb: a browser's window comes forward with its page menu, a bookmark can be dragged out of an open menu, and a menu that closes right after it opened keeps its blur (T1555, T1551, T1560).

## Done when

- [ ] The twelve elements name one commit and a full run on both architectures passes
- [ ] Looked at on the test PC with a real browser: the window behind comes forward on a held right press, and a bookmark is dragged out of its menu

## Log

- 2026-12-25T22:35Z Pinned on base/gpu-container, together with the graphics card in containers and three smaller pieces (T1562, T568, T592, T1172), so that one full run and one session on the test PC serve all. No lock file, global or version changed; the list of what the compositor offers is as before.
- 2026-12-25T22:35Z started
