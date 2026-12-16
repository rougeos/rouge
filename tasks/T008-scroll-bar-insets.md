---
id: T008
title: Scroll bar insets
status: in-progress
owner: scrolling agent
area: kit
created: 2026-12-16
updated: 2026-12-16T23:01Z
---

## Goal

The owner: "because of rounded corners, we will need to support a scrollbar inset, like iOS does." A styling choice on any scrolling element; our own rounded lists, sidebars and windows set it from their corner radius.

## Done when

- [x] Utilities `scroll-bar-inset-t/b/s/e/x/y-*` and `scroll-bar-edge-*` in both style compilers.
- [ ] A rounded element's bar clears its corner by default (measured against macOS).
- [ ] Checks on drawn frames; a canvas entry under Scrolling.
- [ ] Checked by the orchestrator and on `main`.

## Log

- 2026-12-16T22:45Z started
- 2026-12-16T22:45Z names decided with the orchestrator; in its Linux run
- 2026-12-16T22:46Z renderer track_ends written (start and end insets, sized and shrinking on the inset track); utilities renamed to the decided t/b/s/e/x/y and edge, plus scroll-bar-corners-none to turn the automatic corner clearance off; first Linux run: inset check passes under a 44 pt bar, the rounded-corner check failed on a measuring fault (the corner showed in the strip), fixed by taking away a bar-less picture; second run next
- 2026-12-16T22:46Z checked: Utilities `scroll-bar-inset-t/b/s/e/x/y-*` and `scroll-bar-edge-*` in both style compilers.
- 2026-12-16T23:01Z Renderer commit for the track ends made on the shrink branch (848439235, on fd7c19454). Filtered rune-kit-core scroll_bar tests: 106 pass, 1 fails (pose_chrome_tests.rs:995, which also fails at the current pin). Behaviour and snapshots running on Linux.
