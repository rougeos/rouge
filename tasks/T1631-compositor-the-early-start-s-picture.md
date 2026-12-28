---
id: T1631
title: Compositor: the early start's picture stays until the first frame, with no black in between
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-26T12:03Z
parent: T217
---

## Goal

The base shows a picture of ours early in the start (D424, T217). When the compositor takes the screen over there is a moment of black.

Read the screen's present mode at the start and set none when it is already right. Draw the same file as the first frame: centered, in the screen's own pixels, not scaled, on black. Never show a frame with nothing on it.

What was read in the library for it is in specs/35, section 3. It belongs beside step 3 of T985, which rewrites how a screen is lit.

## Done when

- [ ] A start on a virtual card whose screen is already lit in the right mode sets no mode, and its first frame is the early start's picture
- [ ] No empty frame is shown at a start, seen in the pictures of a check
- [ ] The base's coordinator is told, and has seen it in a boot
