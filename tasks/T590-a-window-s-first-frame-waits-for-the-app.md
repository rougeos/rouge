---
id: T590
title: A window's first frame waits for the app's first content
status: queued
owner: coordinator
area: kit
created: 2026-12-23
updated: 2026-12-23T00:32Z
---

## Goal

An app's window is presented once with nothing in it before its first content. Measured by the apps side on 2026-12-22, on main, under a compositor on Linux: five starts of five, the first frame empty and the second holding the folder's rows, 51 to 94 ms later (median 68 ms on a plain start). It is the framework's, not Files': the window's first frame is drawn at the first commit, and an app's content comes with a later one.

The owner's rule for Files is that it opens instantly, and a flash of an empty window reads as slower than a window that appears with its content.

To design first, short: what 'has content' means for the framework (the first commit after the launch was delivered and its effects ran, or a sign the app gives), the longest the window is held back before it is shown anyway, and that a close or a second launch during the hold is still served.

## Done when

- [ ] A short design, read by the coordinator: what the first presentation waits for, its bound, what an app can and need not say, the cases of a close and of a second launch during the wait
- [ ] A check that fails on main: the first frame presented of a started app holds its first content, on both painters and on macOS; a slow app's window is shown at the bound
- [ ] The time from start to the first frame with content is no later than main's second frame, measured
- [ ] changes.md says it; the apps coordinator is told

## Log

- 2026-12-23T00:32Z A correction to the goal's figures, from the apps coordinator, 2026-12-23: 51 to 94 ms was an earlier series, on a start held for a retry. On main, five plain visible starts showed the empty first frame 36.5 to 85.7 ms before the first rows, median 67.6 ms. An interleaved comparison follows from the apps side.
