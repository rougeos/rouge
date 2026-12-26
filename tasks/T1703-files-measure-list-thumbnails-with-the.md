---
id: T1703
title: Files — Measure List thumbnails with the image’s picture reader
status: queued
owner: Files picture agent
area: apps
created: 2026-12-26
updated: 2026-12-26T15:07Z
parent: T524
---

## Goal

T1425 tried the image decoder with supplied bounds. T524 tested List in the mounted browser with a controlled decoder. Put the current browser and the real picture reader together on a disposable TEST guest with generated files.

Follow the listing, visible rows, thumbnail requests and displayed results. Separate the readings a controller can give from pixels or frames observed on screen. Keep the persistent cache choice on T939.

## Done when

- [ ] Check a JPEG, a PNG and an unreadable picture with the real reader. Report the listing time separately from the first correct thumbnail, requested and returned sizes, and which rows kept the file icon.
- [ ] Scroll away and return, replace an image and close during a read. Check that no old thumbnail replaces a newer one and that the reader releases outstanding work. Keep the two background slots bounded.
- [ ] Report the exact build and inputs, what the test simulated and what still needs the installed browser. Stop the test guest and give a replay of the saved observations.
