---
id: T2047
title: Window frame: a title is centered in a window that shows no controls
status: in-progress
owner: t2024-narrow-title
area: kit
created: 2026-12-27
updated: 2026-12-27T12:39Z
---

## Goal

Found with T2024, not new: an app's own window with no controls in it (full screen, or where the platform draws the title bar) and no toolbar keeps the room that balances the controls. So its title stands 31 points left of the window's center.

## Done when

- [ ] In an app's own window that shows no controls (full screen, or a title bar of the platform's), a title without a toolbar is centered in the window; with controls it stays as it is
- [ ] The case own- in the part title-room says so, seen red first

## Log

- 2026-12-27T12:37Z assigned: t2024-narrow-title
- 2026-12-27T12:37Z started
- 2026-12-27T12:39Z States where an app's own window shows no controls, all decided by the backend: full screen (macOS, and our compositor), a title bar shown or the platform's, Linux without our compositor, off-screen and canvas. A new node prop (needsWindowControls) lets the balance leave the layout with them.
