---
id: T768
title: Kit — Return checked pixels for a reusable Files thumbnail
status: queued
owner: unassigned
area: kit
created: 2026-12-23
updated: 2026-12-23T11:42Z
parent: T524
---

## Goal

Files needs to display and cache one thumbnail from a single decode. The current readPicture returns an opaque image. In T758 the trial used generated pixels, a real file opener on macOS and the in-memory queue.

Use the T681 helper and its existing checks. Consider the proposed readPixels(request) returning checked dimensions and RGBA for Files, with readPicture retaining its existing contract for Quick Look and Preview. Coordinate timing with OS T756 and Kit T757. This does not hold up the first T681 run.

## Done when

- [ ] Agree a narrow interface with Apps. Keep the shared size checks, cancellation, time limits and error behavior. A caller displaying only a picture need not hold the raw bytes.
- [ ] Demonstrate one decode can supply both a thumbnail and a reusable set of pixels. Check invalid output and cancellation. Verify the existing picture path remains compatible and tell Apps the tested revision.
