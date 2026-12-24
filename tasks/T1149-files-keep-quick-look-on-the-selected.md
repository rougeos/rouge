---
id: T1149
title: Files — Keep Quick Look on the selected file when rows change order
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T01:24Z
parent: T650
---

## Goal

A picture may still be loading when a folder changes order or the selected row scrolls out of view. Follow the existing Files controller with generated entries, including different file keys whose labels look alike.

Check what happens when a change affects the selected file itself. Separate that from a change that only reorders rows. Keep this independent of the pending designs in T650 and T1133.

## Done when

- [ ] Compare a sort during loading with a sort after the picture appears. Record file opens, cancellations and the item shown.
- [ ] Include a new selection, a refreshed listing, a late picture and a row that leaves the visible set. Record a repeatable case for any wrong result.

## Log

- 2026-12-24T01:24Z started
- 2026-12-24T01:24Z Following the current controller with generated rows and delayed reads. T1030 covered scrolling. This pass checks whether reordering the same rows restarts the selected picture or admits a late one.
- 2026-12-24T01:24Z Tracing exact-key rows through the Files and Kit readers. Comparing a plain sort, viewport changes and a replacement with and without a named watch event.
