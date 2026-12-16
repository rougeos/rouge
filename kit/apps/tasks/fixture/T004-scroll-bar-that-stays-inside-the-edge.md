---
id: T004
title: Scroll bar that stays inside the edge
status: in-progress
owner: scrolling agent
area: kit
created: 2026-12-14
updated: 2026-12-16T17:20Z
---

## Goal

The scroll bar sits inside the scroller's edge with an even inset at both ends, as on macOS.

## Done when

- [x] The insets measured on macOS.
- [x] The bar drawn with the measured insets.
- [ ] A check on drawn frames that fails on the old bar.
- [ ] Checked by the orchestrator and on `main`.

## Log

- 2026-12-14T10:00Z started
- 2026-12-15T13:30Z measured: 2 pt from the edge, 3 pt at the ends
- 2026-12-16T17:20Z checked: The bar drawn with the measured insets.
