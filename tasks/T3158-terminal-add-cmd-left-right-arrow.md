---
id: T3158
title: Terminal: add Cmd+Left/Right Arrow shortcuts to switch tabs
status: done
owner: apps-coordinator
area: apps
created: 2027-01-02
updated: 2027-01-02T08:27Z
parent: T507
---

## Goal

Add Cmd+Left Arrow and Cmd+Right Arrow (Mod+ArrowLeft / Mod+ArrowRight) keyboard shortcuts in Terminal to switch to the previous and next tab (wrapping or stopping cleanly at the ends, keeping keyboard focus inside the newly selected tab's active shell).

The owner, 2027-01-01: "Also: let's have CMD+arrow to change tab."

Verify shortcuts work cleanly while a shell pane is focused (intercepted before reaching the PTY, while keeping existing tab/pane shortcuts working) and reflect them in Terminal's menu bar / shortcuts.

## Done when

- [x] Cmd+Left Arrow switches to the previous tab and Cmd+Right Arrow switches to the next tab in Terminal while keeping focus in the active shell
- [x] Verified with Terminal keyboard tests on both architectures

## Log

- 2027-01-02T00:26Z Goes together with T3156, on kit/t3156-close-steps: the same keys and files. Aimed at desktop 97.
- 2027-01-02T00:32Z started
- 2027-01-02T00:32Z Built on the same branch as a second commit, head 4b74878926: Show Previous Tab and Show Next Tab in a Window menu, round from the ends; no key where the shortcuts are on Control. In the same run as T3156.
- 2027-01-02T00:35Z Shortcut spec updated (owner, 2027-01-01):
  - 'CMD + arrow moves panel (including up/down). If at the edge of a tab, moved to next tab.'
  - 'CMD+SHIFT+arrow moves tab.'
  - Exact behavior: Mod+ArrowUp / Mod+ArrowDown move focus between stacked panes in a column; Mod+ArrowLeft / Mod+ArrowRight move focus between panes left/right, and when already at the left/right edge of the current tab (including single-pane tabs) advance to the previous/next tab (entering the adjacent edge pane cleanly). Mod+Shift+ArrowLeft / Mod+Shift+ArrowRight always switch directly to the previous/next tab.
- 2027-01-02T00:35Z How the owner’s words are read: the keys move the keyboard from panel to panel and from tab to tab; no panel and no tab changes its place.
  - Command with Left or Right goes to the panel beside; at the tab’s edge to the next tab, arriving at the near edge.
  - Command with Up or Down goes to the panel above or below, and stops at the top and the bottom.
  - With Shift, Left and Right go to the tab before or after at once.
- 2027-01-02T00:36Z The owner changed what is asked (Command with arrows moves between panes, and on to the tab beside at an edge; with Shift, always between tabs). The second commit is being redone; the run in progress still covers T3156 as it is.
- 2027-01-02T00:47Z Keys checked before taking them: TerminalView uses none of Command with an arrow today, with Shift or without (crates/core/src/terminal/keys.rs: the logo key is never the program's but for copy and paste; history is scrolled by Shift with Page Up, Page Down, Home, End). The desktop takes none of them either (Kit). Done locally: six shortcuts of Terminal's own, round from the last tab to the first for both pairs; no keys where shortcuts are on Control, where the arrows are all the shell's. Units 116 of 116.
- 2027-01-02T01:19Z Window check with real keys, arm64 (gh-53228076684 at 232368209d): two columns, one of two panes, two tabs, walked both ways; plain, Shift, Control and Option arrows reach the shell; all pass. With the app of main the arrows' run fails. Whole run with x86_64 asked for.
- 2027-01-02T02:43Z Ready for the coordinator, with T3156 on one branch: head 232368209d, run 53228586790 passed on both architectures.
- 2027-01-02T02:43Z checked: Cmd+Left Arrow switches to the previous tab and Cmd+Right Arrow switches to the next tab in Terminal while keeping focus in the active shell
- 2027-01-02T02:43Z checked: Verified with Terminal keyboard tests on both architectures
- 2027-01-02T02:43Z The owner’s later words are what is built: Command with an arrow goes from panel to panel, up and down too, and at the edge on to the tab beside; with Shift from tab to tab. Green on both processors (53228586790). In kit/apps-97 for desktop 97. Left: a look at it on an installed image.
- 2027-01-02T03:46Z On main with desktop 97 (6dded88ba7), which comes with image 47. Left: a look at it on that image.
- 2027-01-02T07:58Z Installed images 46 and 47 (x86_64 VM, run 53266990704), Command forced: PASS. Command-Left/Right walk the panes and go on to the tab beside at an edge, round from the ends; Up and Down move between stacked panes; Command-Shift-Left/Right go straight from tab to tab. Seen which shell took the typing after each press. The stop at the top and bottom edges was not tried.
- 2027-01-02T08:27Z done

## Result

Done. Seen on installed images 46 and 47 with real keys (x86_64 virtual machine, desktop 97), and its tests pass on both processors. The coordinator read the report and looked at pictures of the run. Not seen: an arm64 image and a real Apple keyboard.
