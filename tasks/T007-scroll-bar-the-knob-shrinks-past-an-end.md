---
id: T007
title: Scroll bar: the knob shrinks past an end
status: done
owner: scrolling agent
area: kit
created: 2026-12-16
updated: 2026-12-17T00:21Z
---

## Goal

The owner: "the scrollbar behavior is not correct: its size should shrink when elastic banding at the edge."

## Done when

- [x] The rule measured on a real macOS scroll view.
- [x] Implemented, with a check on drawn frames that fails on the old behavior.
- [x] The renderer commit reviewed and pushed to our fork; the pin moved.
- [x] Checked by the orchestrator and on `main`.

## Log

- 2026-12-16T22:45Z started
- 2026-12-16T22:45Z checked: The rule measured on a real macOS scroll view.
- 2026-12-16T22:45Z checked: Implemented, with a check on drawn frames that fails on the old behavior.
- 2026-12-16T22:45Z rule from 50 pulls on macOS: length = max(26, floor(track x (visible - stretch) / content)), held against the stretched end; 1,070 of 1,075 frames match exactly
- 2026-12-16T22:45Z blocked: the renderer commit is reviewed; it is pushed together with the insets' renderer commit so the pin moves once
- 2026-12-16T22:46Z kit commit rebased onto main; waiting only on the renderer push with the insets' commit
- 2026-12-16T23:47Z unblocked: both renderer commits reviewed and pushed to our fork (fd7c19454, 848439235; tag pin-2026-12-16f); the pin moved on the orchestrator's branch
- 2026-12-16T23:47Z checked: The renderer commit reviewed and pushed to our fork; the pin moved.
- 2026-12-16T23:47Z the orchestrator's check on Linux is running (build against the new pin, behaviour, conformance, snapshots)
- 2026-12-17T00:16Z orchestrator's check passed on the combined tree (unit tests, type check, 212 behaviour, 155 conformance, snapshots at both scales, restart, switches);
  - landed on main as 9ae1297 with the renderer pin at 848439235
- 2026-12-17T00:21Z checked: Checked by the orchestrator and on `main`.
- 2026-12-17T00:21Z done

## Result

Past an end, the scroll bar's knob shrinks as AppKit's does (measured rule), with checks on drawn frames. On main as 9ae1297, renderer pin 848439235.
