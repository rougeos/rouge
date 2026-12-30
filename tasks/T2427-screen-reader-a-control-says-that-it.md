---
id: T2427
title: Screen reader: a control says that it opens something, and whether it is open
status: done
owner: t2200-system-menu
area: kit
created: 2026-12-28
updated: 2026-12-28T20:01Z
parent: T1790
---

## Goal

The kit sets both on every menu button, select and tree row. On Linux the renderer's bridge to the accessibility bus passes neither on, so a screen reader reads "button" and nothing more.

Found by T1790's check of the menu bar.

The repair is a few lines in our fork of the renderer, as a patch for the next move of its pin, with T1118's and T2395's.

## Done when

- [x] On Linux a screen reader is told of a control that it opens a menu or a popover, and of a menu button, a select and a tree row whether it is open
- [x] The change is told as it opens and closes, not only at the next reading
- [x] A check reads both over the accessibility bus, each seen red with its fault; the stored trees are brought up to date
- [x] macOS says what it said before

## Log

- 2026-12-28T16:15Z started
- 2026-12-28T16:17Z The patch is written against f110fd92 and proposed on kit/t2427-says-it-opens (80ccff871), which stands on T1118's branch, as tonight's move of the pin does.
  - Three states in the bridge's one place: that a popup opens, that something opens, that it is open. Each change is told by the comparison that tells the other states.
  - The check 'assistive.opens' reads a menu's button, a select, a sidebar's row with rows inside, and a plain button and row that must say none of it.
  - Next: one hosted job builds with the patch, records the three stored trees, and shows five faults. It waits for one of my two running jobs to end.
- 2026-12-28T16:18Z The job that builds with the patch, records the trees and shows the faults has started: gh-52335105196, a third beside my two on the coordinator's word.
- 2026-12-28T16:51Z Final for the pin: kit/t2427-says-it-opens at ccc856585, two commits on T1118's branch, to be cherry-picked. Sent to the coordinator and to T1118.
  - gh-52335105196 (arm64, the module built with the patch): assistive 18 of 18. A menu's button, a select and a sidebar's row say what opens and whether it is open, and each change is told once. A plain button and a plain row say none of it.
  - Five faults, each red in its own lines and no other: as before the patch, a leaf said closed, never open, no popup, the change not told.
  - The stored tree of the controls has five lines changed; the tables' has none.
  - Not read yet: the demo's stored tree, whose script failed there. gh-52341062556 runs it alone.
  - macOS: the patch touches Linux files alone. Not run on x86_64, nor with Orca.
- 2026-12-28T16:51Z checked: The change is told as it opens and closes, not only at the next reading
- 2026-12-28T17:01Z The demo's stored tree does not change with the patch: gh-52341062556, 43 objects read and 43 stored, no difference. It turns red when a plain control is said to be closed.
  - So all three stored trees are right on kit/t2427-says-it-opens at ccc856585, and nothing is added to that branch.
  - macOS: the patch touches the Linux files alone; no run on macOS has shown it.
- 2026-12-28T17:01Z checked: On Linux a screen reader is told of a control that it opens a menu or a popover, and of a menu button, a select and a tree row whether it is open
- 2026-12-28T17:01Z checked: A check reads both over the accessibility bus, each seen red with its fault; the stored trees are brought up to date
- 2026-12-28T18:41Z The patch is in its last form and built together with the pin's five others (gh-52358235718: 131 tests of the backend, 68 lines of the menus and accessibility parts). The pin is tagged now and goes with the 65th. Left: macOS says what it said before, read from the pin's whole run.
- 2026-12-28T18:41Z The renderer's patch of this task is in the pin for the 65th: tag pin-2026-12-28e, commit 6dc0e9b9 of the fork, on branch kit/t1118-pin (59e0c1a5d). Not on main yet.
- 2026-12-28T19:19Z In the 65th's joint tree (kit/joint-65), on main with that build, about 22:30Z. The compositor's run of that tree is green on both processors.
- 2026-12-28T19:56Z On main with the 65th build (3d698d72c). In the renderer that this build uses. Left: macOS says what it said before.
- 2026-12-28T19:59Z checked: macOS says what it said before
- 2026-12-28T19:59Z On main with the 65th build (3d698d72c), the renderer's patch with the pin.
  - macOS, read from the pin's whole run (52360570981, 59e0c1a5d): both macOS jobs passed. Its checks of what a screen reader is told of a list, a table and a sidebar pass, 12 of 12 lines, names and descriptions with them.
  - The limit: no check on macOS reads whether a control says that it opens something or is open. That it is as before there rests on the patch, which touches the Linux files alone.
- 2026-12-28T19:59Z A number corrected: the macOS lines for a list, a table and a sidebar are 13 of 13, not 12. The names and descriptions are lines of their own ('description'), and they pass too.
- 2026-12-28T20:01Z done

## Result

On main with the 65th build (3d698d72c). On Linux a screen reader hears that a control opens something, and whether it is open. The patch touches the Linux files alone; no check on macOS reads this.
