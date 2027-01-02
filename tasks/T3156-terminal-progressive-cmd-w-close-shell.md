---
id: T3156
title: Terminal: progressive Cmd+W close (shell -> tab -> window)
status: done
owner: apps-coordinator
area: apps
created: 2027-01-02
updated: 2027-01-02T08:27Z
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

- [x] Cmd+W closes the active pane when multiple panes exist in the tab, closes the tab when it has only one pane left, and closes the Terminal window when no tabs remain (or on the picker)
- [x] Cmd+Shift+W continues to close the whole window directly, and the menu bar reflects the shortcuts cleanly
- [x] Covered by Terminal unit and window shortcut tests on both architectures

## Log

- 2027-01-02T00:22Z Being built on kit/t3156-close-steps, aimed at desktop 97 (96 is complete and waits for its landing run).
  - Closing a pane or a tab does not end its shell, as today: it goes on and is found again in the sessions menu.
  - Sessions in that menu do not count as tabs: with the last tab of the one that is shown, the window closes.
  - Plain Control-W stays the shell’s own.
- 2027-01-02T00:22Z started
- 2027-01-02T00:22Z Started: worktree and branch kit/t3156-close-steps from origin/main.
- 2027-01-02T00:26Z Code written on the branch: Command-W closes pane, tab, window; the menu row follows (needs a handler title and a hidden flag in kit/packages/commands). T3158 will follow as a second commit.
- 2027-01-02T00:32Z Pushed, head 4b74878926. Units: 10 of the new tests fail without the change. A whole run with x86_64 asked for; it carries the window check (part terminal-keys, shard 3).
- 2027-01-02T01:19Z Window check with real keys, arm64, hosted trial gh-53228076684 at 232368209d: 31 of 31 with the change; with the app of main it fails 5 and stops early. Found there: a window's shortcut still acts behind an open menu (the library's, T3176). Whole run with x86_64 asked for.
- 2027-01-02T02:07Z Read by the coordinator, with T3158: yes. It is joined on kit/apps-97 (57288e0d20), where the name a command can take from its handler, built here and in T3165, is one. Kit has read that and said yes. Left: the x86_64 jobs of its own run.
- 2027-01-02T02:43Z Ready for the coordinator: head 232368209d, whole run 53228586790 passed on arm64 and x86_64 (152 stage rows: 25351 pass, 0 fail, 2 unjudged and unrelated; terminal-keys ran on both). Merges clean into main.
- 2027-01-02T02:43Z checked: Cmd+W closes the active pane when multiple panes exist in the tab, closes the tab when it has only one pane left, and closes the Terminal window when no tabs remain (or on the picker)
- 2027-01-02T02:43Z checked: Cmd+Shift+W continues to close the whole window directly, and the menu bar reflects the shortcuts cleanly
- 2027-01-02T02:43Z checked: Covered by Terminal unit and window shortcut tests on both architectures
- 2027-01-02T02:43Z The run with both processors is green: 53228586790, head 232368209d, 31 of 31 window checks with real keys on each. In kit/apps-97, which Kit has for desktop 97.
  - Left and right go round from the last tab to the first.
  - With Control as the shortcut key, closing step by step and the arrows have no keys: the shell needs them. Control-Shift-W closes the window; changing that is one of the three questions in T3165.
  - Left: a look at it on an installed image, with real shells.
- 2027-01-02T03:46Z On main with desktop 97 (6dded88ba7), which comes with image 47. Left: a look at it on that image.
- 2027-01-02T07:58Z Installed images 46 and 47 (x86_64 VM, run 53266990704), real keys, Command forced as the shortcut key (the VM has a PC keyboard): PASS. Four panes in three tabs closed with Command-W one step at a time (panes, then tabs, then the window), the keyboard staying in a shell each time.
  - Command-W on a window with no tab closes it; Command-Shift-W closes a whole window at once. With Control as the key, Control-W stays the shell's and Control-Shift-W closes the window. The menus were looked at only with one pane.
- 2027-01-02T08:27Z done

## Result

Done. Seen on installed images 46 and 47 with real keys (x86_64 virtual machine, desktop 97), and its tests pass on both processors. The coordinator read the report and looked at pictures of the run. Not seen: an arm64 image and a real Apple keyboard.
