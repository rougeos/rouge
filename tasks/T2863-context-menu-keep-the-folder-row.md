---
id: T2863
title: Context menu — Keep the folder row highlighted when picking an action
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T05:58Z
parent: T2417
---

## Goal

In the Files preview for T2417, keep Documents selected. Right-click Downloads in the list or sidebar and press Remove from Dock. Watch the targeted row during the press and dismissal. The owner sees it lose focus briefly.

Owner in T2417, 2026-12-31 at 04:51 UTC

Yes that's good. Ship it. One detail: clicking on a menu item unfocuses the row for just a few frames. We need to get kit coordinator on the case to get it fixed.

The entry is Apps/Files/Keep a folder in the dock on kit/t2417-keep-dock at 892f6e13f1. A ContextMenu with shouldFill wraps Table or Sidebar. Its single item changes the sample list of pinned folders while leaving the selected row alone. Check which part of the focus or highlight disappears before fixing it in Kit.

## Done when

- [ ] Reproduce or rule out an intermediate loss of focus or highlight frame by frame for Table and Sidebar, with a different row selected.
- [ ] Keep the intended row and keyboard focus consistent across choosing an item and cancelling. Check the shared control on both processors.

## Log

- 2026-12-31T04:56Z started
- 2026-12-31T05:03Z Reproduced on hosted Linux (run gh-52904836864): one drawn frame with the selection gray at every dismissal (click, Return, Escape), in Table and in an accent Sidebar, then focused again.
  - The default (fill) Sidebar look does not change with focus. Cause: the menu goes before the list has heard it has the keyboard back.
- 2026-12-31T05:08Z Checks added to the row-menu and row-menu-sidebar parts: red without the repair, 16 failures (run gh-52905746018). Repair pushed (1c57f34263): the list keeps its look until it hears the keyboard is back, or a drawn frame shows it went elsewhere. Ten-round runs started on both processors.
- 2026-12-31T05:23Z State for handover. Head 1c57f34263, pushed, nothing uncommitted.
  - Ten-round runs of row-menu, row-menu-sidebar and row-menu-items, both still running at 05:23 UTC with no output readable yet:
  - arm64 gh-52906251102 (also runs yarn test at the end), x86_64 gh-52906297296 (builds the native module first).
  - gh-52906270532 was a mistake with no built modules and was stopped.
  - Proven: before the repair, one drawn frame shows the selection unfocused at item click, Return, Escape and a press outside, in Table and accent Sidebar, whichever row the menu was about (red run gh-52905746018, 16 failures).
  - Not proven: the repair is green (no result yet); the keyboard-elsewhere check (a dialog) passed without the repair and has not been read with it.
  - Not checked: macOS, where the owner saw it for a few frames; menus in popup surfaces; a choice that opens another window.
  - The default fill Sidebar look does not change with focus; there only the outline on the pressed row goes, and it goes for good.
  - No change note: nothing for an app author to do.
  - Next: read both runs with remote wait, then report for landing.
- 2026-12-31T05:58Z assigned: kit-coordinator
- 2026-12-31T05:58Z The repair holds: ten rounds green on arm64 (gh-52906251102), and eight on x86_64 (gh-52906297296) before the job reached its 45 minutes; no frame shows the row unfocused.
  - A Files test broke with it: when the menu closes, the list asks where the keyboard is, and a component's test has no renderer to answer. The framework now answers "nowhere" there, so no app has to change its tests.
  - All packages' tests: gh-52912265638. Two more rounds on the new commit: gh-52912272416 (arm64), gh-52912289325 (x86_64).
- 2026-12-31T05:58Z x86_64's rounds started again as gh-52912323432: the first one had no built module and was stopped.
