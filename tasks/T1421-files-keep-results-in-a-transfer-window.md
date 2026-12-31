---
id: T1421
title: Files — Keep results in a transfer window until the person closes them
status: done
owner: Files transfer design agent
area: apps
created: 2026-12-24
updated: 2026-12-28T02:44Z
parent: T797
---

## Goal

In T1420 a collapsed group disappears after its last active transfer finishes with the browser closed. T1416 also supplies the same callback for minimizing a window and closing it. Match the existing queue’s distinction between work and results in the separate design preview.

Closing a result should acknowledge only the completed rows shown together. A pop-out keeps its own row. Rejoining, collapsing or minimizing should never clear a warning or stop a transfer.

## Done when

- [x] Keep unfinished work visible after the last browser closes. Show the final destinations to check until an explicit close. Preserve the other windows, speeds, conflicts and sample controls.
- [x] Review the grouped and separate examples at both widths and in both appearances. Retain the four existing entry names. Keep the current T797 target unchanged until coordinator review. No native checks, live operations or integration before the owner reviews the design.

## Log

- 2026-12-24T11:44Z started
- 2026-12-24T11:44Z Started from the signed T1416 sample in a separate checkout. The last browser needs a distinct result state. Collapse and Rejoin keep their rows, and Close must leave the separate windows and any unfinished work alone.
- 2026-12-24T11:47Z The sample keeps the original three destination warnings and lets the last clean copy finish. Group Close acknowledges that group only. Minimize is disabled on a result group without a browser. The first compact drawing showed that a separate window could cover the other group’s count and arrows, so I am adjusting its starting position.
- 2026-12-24T11:48Z Prepared the three-file sample change against 43c5f2343. In the compact view the group’s count and scrolling controls stay above separate windows. Three of five rows fit without the browser. Close covers the whole terminal group, including scrollable rows, leaving a separate result or a running copy alone.
  - Reviewed light and dark offscreen drawings at both widths with the existing matched module. The collapsed summary reads 164.5 MB/s, split into 123.5 and 41 MB/s. These are generated design states only. No live operation, interaction checks, registration or owner thread change.
- 2026-12-24T11:48Z checked: Keep unfinished work visible after the last browser closes. Show the final destinations to check until an explicit close. Preserve the other windows, speeds, conflicts and sample controls.
- 2026-12-24T11:48Z checked: Review the grouped and separate examples at both widths and in both appearances. Retain the four existing entry names. Keep the current T797 target unchanged until coordinator review. No native checks, live operations or integration before the owner reviews the design.
- 2026-12-24T11:48Z blocked: Awaiting Apps review of the design and offscreen drawings before any change to the T797 preview.
- 2026-12-24T11:50Z The signed three-file preview at 2f1df707e matches the reviewed patch. The progress control is still a separate local dependency. Posted iteration 6 on T797 with the same four entries.
- 2026-12-24T11:50Z blocked: Waiting for the T797 design review. No interactive checks, native windows or integration yet.
- 2026-12-28T02:44Z done

## Result

The grouped and separate designs preserve completed results until explicit close. T797 retains the design decision and native window checks.
