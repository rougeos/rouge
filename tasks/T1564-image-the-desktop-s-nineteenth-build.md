---
id: T1564
title: Image: the desktop's nineteenth build
status: done
owner: os-coordinator
area: os
created: 2026-12-25
updated: 2026-12-26T01:00Z
---

## Goal

The image carries the desktop from Kit's commit b7b9d52fb: a browser's window comes forward with its page menu, a bookmark can be dragged out of an open menu, and a menu that closes right after it opened keeps its blur (T1555, T1551, T1560).

## Done when

- [x] The twelve elements name one commit and a full run on both architectures passes
- [x] Looked at on the test PC with a real browser: the window behind comes forward on a held right press, and a bookmark is dragged out of its menu

## Log

- 2026-12-25T22:35Z Pinned on base/gpu-container, together with the graphics card in containers and three smaller pieces (T1562, T568, T592, T1172), so that one full run and one session on the test PC serve all. No lock file, global or version changed; the list of what the compositor offers is as before.
- 2026-12-25T22:35Z started
- 2026-12-25T23:49Z Seen on the test PC: it starts, the open apps come back, and the desktop's two cases with a real browser hold. It lands with a full run of its own (51866491629), apart from the graphics card in containers.
- 2026-12-26T01:00Z checked: The twelve elements name one commit and a full run on both architectures passes
- 2026-12-26T01:00Z checked: Looked at on the test PC with a real browser: the window behind comes forward on a held right press, and a bookmark is dragged out of its menu
- 2026-12-26T01:00Z done

## Result

On main since 2026-12-25. The full run 51866491629 is green on both architectures: 258 checks pass, 6 are recorded, none failed.

On the test PC, with a real browser: a held right press brings the window behind forward, and a bookmark is dragged out of its menu.
