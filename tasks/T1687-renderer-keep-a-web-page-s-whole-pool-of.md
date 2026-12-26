---
id: T1687
title: Renderer: keep a web page's whole pool of large buffers imported
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-26T14:32Z
parent: T1656
---

## Goal

A web page's pictures come from the engine in a pool of buffers that it uses in turn, eleven of them.

The renderer remembers the buffers it has imported, up to 512 MiB in all. At 5120x2880 that is eight. With eleven in turn it would find none of them again, and would import one at every picture.

This was read in the source, in the study of a page's way to the screen (T1660, kit/docs/proposals/web-view-frames.md). It has not been measured, and no graphics card has run a page yet.

- First a reading on a real card: whether it happens, and what an import costs.
- Then the smallest change: count by producer, or raise the limit for a producer whose pool is known.

## Done when

- [ ] A producer with 11 buffers of 5120x2880 is imported once a buffer and never again while its pool stays the same
- [ ] What the renderer keeps alive has a limit that is written down, and a producer that never repeats a buffer stays under it
- [ ] The change is a commit on our fork with its patch file here, and the pin moves with it
