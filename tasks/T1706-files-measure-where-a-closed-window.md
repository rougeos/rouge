---
id: T1706
title: Files — Measure where a closed window reopens on the desktop
status: queued
owner: Files placement agent
area: apps
created: 2026-12-26
updated: 2026-12-26T15:21Z
parent: T1490
---

## Goal

T1490 gives Files the placement ID of the last window closed. Check the two cases that do not need session restore on a disposable guest. T1684 and T1509 cover restart separately.

Use the delivered Files launcher on a compatible installed image when available. If the image predates 022b60835, identify the installed inputs and try that Files revision with the guest’s own compositor separately. Keep an installed result distinct from any staged comparison.

## Done when

- [ ] Record the image, app revision and launch route. Move and resize a window, close it and check the first new window’s position, size and folder against the old one.
- [ ] Close two distinct windows in both orders. Check that only the next window takes the last place and its neighbor has a different identity. Record which observations need a newer image.
- [ ] Check the actual window bounds, not just the stored IDs. Save a replay or report the exact missing input for the installed check, then stop the guest.
