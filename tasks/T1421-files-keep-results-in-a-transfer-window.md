---
id: T1421
title: Files — Keep results in a transfer window until the person closes them
status: in-progress
owner: Files transfer design agent
area: apps
created: 2026-12-24
updated: 2026-12-24T11:44Z
parent: T797
---

## Goal

In T1420 a collapsed group disappears after its last active transfer finishes with the browser closed. T1416 also supplies the same callback for minimizing a window and closing it. Match the existing queue’s distinction between work and results in the separate design preview.

Closing a result should acknowledge only the completed rows shown together. A pop-out keeps its own row. Rejoining, collapsing or minimizing should never clear a warning or stop a transfer.

## Done when

- [ ] Keep unfinished work visible after the last browser closes. Show the final destinations to check until an explicit close. Preserve the other windows, speeds, conflicts and sample controls.
- [ ] Review the grouped and separate examples at both widths and in both appearances. Retain the four existing entry names. Keep the current T797 target unchanged until coordinator review. No native checks, live operations or integration before the owner reviews the design.

## Log

- 2026-12-24T11:44Z started
- 2026-12-24T11:44Z Started from the signed T1416 sample in a separate checkout. The last browser needs a distinct result state. Collapse and Rejoin keep their rows, and Close must leave the separate windows and any unfinished work alone.
