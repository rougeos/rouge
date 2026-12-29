---
id: T2607
title: Files — Announce Large Icons and the selected item as it changes
status: queued
owner: t2607-icons-spoken
area: kit
created: 2026-12-29
updated: 2026-12-29T11:51Z
parent: T1105
---

## Goal

A person using a screen reader cannot tell which item they would open after switching from List to Large Icons.

In Files, select Study between Change and Readme.txt. Move focus to the View control. Press Left to reach Large Icons, then Space to choose it. Tab into the grid, then press Right.

On desktop 71 in hosted arm64 run 52513761448, Orca 50.3 said Large Icons was unselected before Space and then said nothing. On entering the grid it announced one row and three columns without naming Study. Right selected Readme.txt in Files and on AT-SPI, with no reader output.

Check the shared SegmentedControl and IconGrid with Kit’s T2602 review. Report any app responsibility to Apps.

## Done when

- [ ] Reproduce the switch and selection on a minimal Kit example. Compare checked state, focus and selection events with the Orca transcript.
- [ ] A keyboard user can hear which view was chosen, which file has focus on entry and which item is selected after an arrow. Keep the selection and keyboard behavior intact.

## Log

- 2026-12-29T11:51Z assigned: t2607-icons-spoken
