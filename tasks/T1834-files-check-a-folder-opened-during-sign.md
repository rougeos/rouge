---
id: T1834
title: Files — Check a folder opened during sign-in
status: queued
owner: Files launch agent
area: apps
created: 2026-12-26
updated: 2026-12-26T23:08Z
parent: T1709
---

## Goal

Kit T1806 will start apps whose windows were open at sign-out. Files already runs without a window from sign-in. Check the single browser on main when an explicit Open arrives while Files is restoring or reaches it first.

Use the recorded window host and temporary folders, away from all previews. Distinguish the orders Files can see from the desktop’s responsibility for ordering and focus. Leave the installed sign-in check with T1806.

## Done when

- [ ] Hold each folder read in turn. Check the final folder, placement, reply to each Open and number of browsers when Open or restore arrives first. Include an unknown placement and a refused folder.
- [ ] Record a replay against the current startFiles handler, with checks that would catch a lost Open or a duplicate browser. Name any remaining installed checks and report a failing order without changing product code.
