---
id: T688
title: Web view: a page that takes another's place is told its size
status: in-progress
owner: t642-table-pictures
area: kit
created: 2026-12-23
updated: 2026-12-23T09:50Z
---

## Goal

Two pages that take turns in one place, as tabs do, are each drawn at the right size.

Today a web view whose source changes in a box that keeps its size is never told that size. By reading, not run yet: the second page stays blank, or keeps an old size, until the window is resized.

The renderer tells a box its size once for each element name (kit/crates/backend-rune/src/surface.rs, element()). A box kept by name, as pictures now have, would do.

Found by the agent of T642 while fixing the same fault in pictures (T672).

## Done when

- [ ] A check swaps two sources in one box and fails on today's code: the second is drawn at the box's size, with no resize of the window
- [ ] The same for a new element that takes the place and the name of one that just left
- [ ] Landed on main, with both processors read

## Log

- 2026-12-23T09:49Z Started on kit/t688-web-view-size, cut from main at bea912c79. First the check that shows the fault, then the change.
- 2026-12-23T09:50Z started
- 2026-12-23T09:50Z Started on kit/t688-web-view-size, cut from main at bea912c79. First the check that shows the fault, then the change.
