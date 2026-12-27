---
id: T2046
title: Sidebar — Distinguish identically named rows and their disclosure buttons by ear
status: in-progress
owner: t2038-action-names
area: kit
created: 2026-12-27
updated: 2026-12-27T12:37Z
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
- 2026-12-27T12:13Z started
- 2026-12-27T12:13Z Built at ea10cb913 (badgeLabel on SidebarItem, as List's). Hosted jobs gh-52106808491 (arm64) and gh-52106814594 (x86_64), with faults put back.
- 2026-12-27T12:15Z First runs: every record was sent again at each render with a new actions array (the plain test saw it, as on main's code), and the test pane widened jc. Both fixed at 72ec283a4; jobs gh-52106969062 (arm64), gh-52106977720 (x86_64).
- 2026-12-27T12:36Z Read and joined into the forty-first version. Found on the way: an app that writes its actions anew at each render had every row of the sidebar sent again; that is gone.
- 2026-12-27T12:37Z Done at 72ec283a4, same runs as T2038's last entry. Apps: the kit changes page has one example with badge, badgeLabel and the action's function.
