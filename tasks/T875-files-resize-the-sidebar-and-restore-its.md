---
id: T875
title: Files — Resize the sidebar and restore its width with the window
status: in-progress
owner: Files sidebar design agent
area: apps
created: 2026-12-23
updated: 2026-12-23T14:58Z
parent: T822
---

## Goal

Use the shared split view from Kit T822. A person can drag the sidebar divider, hide the sidebar and restore it. Keep the folder listing intact and let it use the rest of the window. Preserve the existing view and selection across changes.

## Done when

- [ ] Compare a normal window with 680 × 360 in both appearances. Check the boundary between the scroll bar and divider, keyboard changes, Escape, focus on collapse and reopening from the toolbar. Run the design through its task before verification.
- [ ] Restore preferred width and hidden state separately from the window record. Save a completed resize once. A narrow window and a cancelled drag must leave the preferred width intact. Exercise two windows and a restart.
- [ ] Verify the approved behavior on the shared build and on an installed Files launch from main.

## Log

- 2026-12-23T14:55Z Kit confirmed in T822 that Files will be the first two-pane example. The divider will have an accessible label, and the content gets focus when a focused sidebar collapses. Use the 680 × 360 case alongside the normal window.
- 2026-12-23T14:58Z First check how Files currently saves the window and how the new Kit control reports width. The proposed width belongs with a window, separate from any folder preference still open in T637. Confirm compatibility before editing data formats.
- 2026-12-23T14:58Z started: Reviewing window records, migration compatibility and the first Kit T822 sample before proposing how to save sidebar width. No schema edits.
