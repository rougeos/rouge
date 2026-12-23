---
id: T988
title: Files — Measure Quick Look decoding while thumbnails are busy
status: queued
owner: Files pictures agent
area: apps
created: 2026-12-23
updated: 2026-12-23T19:16Z
parent: T650
---

## Goal

T906 followed the selection to the start of a picture request. Measure the rest of the read with the actual Files queue and a Linux decoder. T102 covers drawing and the window.

Use generated pictures. Compare a quiet queue with a browser and dialogs loading thumbnails. Show whether a new selection gets a foreground read while both background slots are busy.

## Done when

- [ ] Time the first 1040 × 650 picture and switches under both loads. Include a slow photo, a change during a read and a selection with a thumbnail already in progress. Separate request, decode and cancellation evidence from any simulated work.
- [ ] Count actual overlapping reads and releases. Record the machine and method, compare to T906 and T681 and send any measured bottleneck to its owner. Leave UI choices and disk caching separate.
