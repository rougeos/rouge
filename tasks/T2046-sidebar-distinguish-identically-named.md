---
id: T2046
title: Sidebar — Distinguish identically named rows and their disclosure buttons by ear
status: queued
owner: t2038-action-names
area: kit
created: 2026-12-27
updated: 2026-12-27T12:12Z
parent: T2031
---

## Goal

In T2032 two external disks both show the label “Atlas 7”. Their separate badges say Disk 1 and Disk 2. Both tree items currently announce “Atlas 7” and both disclosure buttons announce “Collapse Atlas 7”. A person navigating by row or button cannot tell them apart. T2038 addresses the Eject actions only.

For a minimal example use two expanded SidebarItem rows with the same label, distinct badges and one child each. Let the app supply a localized accessible name for each item while preserving its visible label and badge. Use it for both the tree item and disclosure if appropriate.

## Done when

- [ ] The rows and both Expand and Collapse names distinguish the two disks before and after reordering or removing one. Keep existing ordinary labels and counts working.
- [ ] Tell Apps how to use this with the T2038 action label. Keep names bound to row identity in the template.

## Log

- 2026-12-27T12:12Z assigned: t2038-action-names
