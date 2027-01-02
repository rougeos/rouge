---
id: T3156
title: Terminal: progressive Cmd+W close (shell -> tab -> window)
status: queued
owner: apps-coordinator
area: apps
created: 2027-01-02
updated: 2027-01-02T00:22Z
---

## Goal

Wire Cmd+W (Mod+W) in Terminal (apps/terminal/src/terminal.tsx & workspace.tsx) to follow the standard progressive close hierarchy instead of ignoring Mod+W or closing the whole window:

The owner, 2027-01-01: "In terminal: CMD+W should close the current shell, and when there's only one left in a tab should close the tab. And only if there are no tabs left should close the window."

Behavior:
- Multiple panes/shells in the active tab -> Cmd+W closes the active pane/shell and moves focus to a remaining pane in that tab.
- Last pane/shell in the active tab, with other tabs open -> Cmd+W closes the active tab and selects an adjacent tab.
- Last pane/shell in the last tab (or when no tab/shell is open, e.g. on the picker) -> Cmd+W closes the Terminal window.
- Keep Cmd+Shift+W (Mod+Shift+W) as Close Window (closes the whole window directly), and reflect the commands cleanly in Terminal's File menu.

## Done when

- [ ] Cmd+W closes the active pane when multiple panes exist in the tab, closes the tab when it has only one pane left, and closes the Terminal window when no tabs remain (or on the picker)
- [ ] Cmd+Shift+W continues to close the whole window directly, and the menu bar reflects the shortcuts cleanly
- [ ] Covered by Terminal unit and window shortcut tests on both architectures

## Log

- 2027-01-02T00:22Z Being built on kit/t3156-close-steps, aimed at desktop 97 (96 is complete and waits for its landing run).
  - Closing a pane or a tab does not end its shell, as today: it goes on and is found again in the sessions menu.
  - Sessions in that menu do not count as tabs: with the last tab of the one that is shown, the window closes.
  - Plain Control-W stays the shell’s own.
