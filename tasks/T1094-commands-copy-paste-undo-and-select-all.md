---
id: T1094
title: Commands: Copy, Paste, Undo and Select All from a menu reach the text field with the focus
status: in-progress
owner: t194-overlays
area: kit
created: 2026-12-23
updated: 2026-12-23T23:13Z
---

## Goal

A menu's Copy, Paste, Undo and Select All work in the text field that has the focus.

Today their keys do, and the menu's items do not: the item is drawn disabled while a field has the focus, although Command-C works. `kit/docs/commands.md`, "Left out", names what is missing: a request to the core that asks the focused field to do it.

Found while T741 was designed: a list of shortcuts and the launcher run commands from outside the window, as a menu does, so they would show Copy as not available too. The kit coordinator, 2026-12-23: it matters on its own, as a menu's Copy in our apps is wrong today.

It comes after T741's design round.

## Done when

- [ ] Cut, Copy, Paste, Undo, Redo and Select All picked from a menu do in the focused text field what their keys do there
- [ ] Such an item is enabled exactly when the field can do it, and disabled when no field has the focus and nothing in the app handles it
- [ ] An app's own Copy (a list, a table) goes on working when no field has the focus
- [ ] Checked by behavior on Linux and macOS, each check seen to fail first; kit/docs/commands.md and kit/docs/changes.md say it

## Log

- 2026-12-23T23:13Z started: reading first: how a menu's Copy, Paste, Undo and Select All could reach the field that has the focus
