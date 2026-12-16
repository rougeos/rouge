---
id: T008
title: Scroll bar insets
status: in-progress
owner: scrolling agent
area: kit
created: 2026-12-16
updated: 2026-12-16T22:45Z
---

## Goal

The owner: "because of rounded corners, we will need to support a scrollbar inset, like iOS does." A styling choice on any scrolling element; our own rounded lists, sidebars and windows set it from their corner radius.

## Done when

- [ ] Utilities `scroll-bar-inset-t/b/s/e/x/y-*` and `scroll-bar-edge-*` in both style compilers.
- [ ] A rounded element's bar clears its corner by default (measured against macOS).
- [ ] Checks on drawn frames; a canvas entry under Scrolling.
- [ ] Checked by the orchestrator and on `main`.

## Log

- 2026-12-16T22:45Z started
- 2026-12-16T22:45Z names decided with the orchestrator; in its Linux run
