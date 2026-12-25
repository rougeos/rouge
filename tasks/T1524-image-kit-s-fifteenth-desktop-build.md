---
id: T1524
title: Image: Kit's fifteenth desktop build
status: in-progress
owner: t1335-pin
area: os
created: 2026-12-25
updated: 2026-12-25T05:58Z
parent: T1335
---

## Goal

The image takes the desktop's fifteenth joint build, 8075b1da, on base/desktop-pin15.

It takes along:

- 20 s for the start of the units that start a compositor, since a start without a graphics card may wait 10 s for one.
- base/module-once (T1491): this branch's run is its proof.
- base/kernel-reach (T513), so that main gets one run for both.

## Done when

- [ ] The pins are at 8075b1da and a full run is green
- [ ] Both image jobs say kit_module_packed=yes
- [ ] The coordinator read the head before the push, and the run after it

## Log

- 2026-12-25T05:58Z started
