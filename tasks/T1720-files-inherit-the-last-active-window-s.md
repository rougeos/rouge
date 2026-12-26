---
id: T1720
title: Files — Inherit the last active window’s view and sidebar width
status: queued
owner: Files state agent
area: apps
created: 2026-12-26
updated: 2026-12-26T16:08Z
parent: T786
---

## Goal

D530 separates the choices for a new window from the saved state of one reopened. T1709 needs that distinction before several browsers can run together. A closed browser can leave the last used choices behind without leaving its folder or selection open.

Use the existing SQLite window store. T775 covers drawing each view and T875 covers the divider. Folder sorting remains separate in T637.

## Done when

- [ ] Keep a window’s view and preferred sidebar width while navigating. An explicit new browser inherits those two choices from the last active browser and can change them independently.
- [ ] Exercise both focus and close orders, a restart and a delayed callback from a retired browser. Restoring in a different order must not overwrite saved choices or confuse focus with creation.
- [ ] Upgrade existing rows without disturbing placements, visits or pending transfers. Test rollback and retry, review the combined launcher, and read the Files checks on both Linux targets.
