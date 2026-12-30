---
id: T2769
title: Files — Match a new window to the size of the front window
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-30
updated: 2026-12-30T08:13Z
parent: T1709
---

## Goal

The Mac coordinator reported this on the M1 Air with image 28. A person who resizes Files and opens another window should get the same size. If no browser is open, use the last closed window’s size as in D245. Keep separate placement and fresh history.

## Done when

- [ ] Check New Window after resizing two browsers differently, then switch focus and repeat. Keep the other window’s position, selection and history intact.
- [ ] Check a fresh launch, both close orders and restoration of separate sizes. Verify the menu, shortcut and dock on an installed desktop with Kit.

## Log

- 2026-12-30T08:13Z started
- 2026-12-30T08:13Z From the Mac coordinator’s report of the Air trial on December 29, 2026
  - “New file window should match size of currently focused window (or last closed window). Same as Studio logic.”
- 2026-12-30T08:13Z T1490 and T1706 confirmed the last closed window’s size on the installed desktop. T2589 handles placement. Checking how Files supplies the initial size of a second window for the menu and the dock.
