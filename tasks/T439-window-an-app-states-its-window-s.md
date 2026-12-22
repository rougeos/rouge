---
id: T439
title: Window: an app states its window's minimum size
status: queued
owner: unassigned
area: kit
created: 2026-12-22
updated: 2026-12-22T05:46Z
---

## Goal

An app has no way to say how small its window may get.

Found in T410 (2026-12-22): the renderer keeps a window at its stated minimum on Linux, and ours defaults to 420x400. The agent canvas got a launcher option for its own case, but there is no prop on the window for it, so an app whose window should shrink below its opening size (a small utility, a palette) cannot ask on Linux. On macOS every size asked is given, below the minimum too, so the two systems differ today.

What is wanted: a minimum size (and, if it comes for free, a maximum) as a prop of the window, the same on Linux and macOS, with the default written down.

## Done when

- [ ] A window prop states the minimum size; the window cannot be made smaller by the person or by the app on Linux and macOS, shown by a check on each.
- [ ] The default minimum is written in the docs, and the canvas uses the prop instead of its launcher option.
- [ ] Checked by the coordinator and on main; an entry in the notes for app authors.
