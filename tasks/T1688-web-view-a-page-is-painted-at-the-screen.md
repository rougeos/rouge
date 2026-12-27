---
id: T1688
title: Web view: a page is painted at the screen's scale on Linux
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-26T14:36Z
parent: T1656
---

## Goal

On Linux a web page is painted with one pixel a point where the screen has two, so its text is soft. On macOS it is right.

- The engine asks us for the screen's scale, is told 2, and paints at 1 all the same. Forcing the scale from its command line changes nothing (T1660).
- It is the same with frames from the processor and with frames from a graphics card, seen on one of the two real machines.

First look at what the engine's off-screen mode reads on Linux when it makes its picture, and at which moment. If only our own embedding can repair it, say so with the place in the source.

## Done when

- [ ] On Linux a page in a view at scale 2 is painted with two pixels a point, on an open view and on a new one, at whole and at broken scales
- [ ] The view's own check of it (web-probe) passes on both processor types
- [ ] The cause is written in the page on frames (kit/docs/proposals/web-view-frames.md)
