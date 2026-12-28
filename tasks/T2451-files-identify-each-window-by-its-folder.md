---
id: T2451
title: Files — Identify each window by its folder in the dock and window switcher
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-28
updated: 2026-12-28T18:47Z
parent: T1709
---

## Goal

Two Files windows currently have the same name in the dock and window switcher. Give each window the title already shown in its header so a person can choose the right folder.

Kit requested this for the desktop with minimized windows (T2390). Use only the visible name. Keep paths out of the desktop title and keep the window’s existing identity.

## Done when

- [ ] The desktop title follows the visible Files header for Home, a named folder and a selected folder in Columns. A name that contains invalid text is shown the way Files displays it.
- [ ] Two windows navigate independently and reopen with their own titles. Verify the title changes on both architectures without changing window identity or saved placement.
- [ ] On the installed desktop, minimize windows in different folders and confirm that the dock menu and window switcher distinguish them by name.

## Log

- 2026-12-28T18:47Z started
