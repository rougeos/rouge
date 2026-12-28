---
id: T1670
title: Table — Open a context menu for the row under the pointer
status: done
owner: t642-table-pictures
area: kit
created: 2026-12-26
updated: 2026-12-27T16:40Z
parent: T771
preview: canvas kit/t1670-row-menu: Table: a menu for its rows
---

## Goal

Files needs app actions on the row where a person opens the context menu. Select Notes and secondary-click Music. Move to Trash must target Music or be unavailable there, even if the previous selection was Notes.

Table supplies selection and open callbacks. A ContextMenu around the whole table has no row key. Guessing from window coordinates also risks treating the heading or a blank area as a row after scrolling.

## Choice

When you right-click a row that is not selected, should that row have an outline while its menu is open?

The menu is then about that row alone, and the selected rows stay as they were. The outline says which row that is, so that "Move to Trash" is never a surprise.

It goes when the menu closes, and nothing else in the window has a ring meanwhile. A right-click on a selected row draws no outline: the menu is about all the selected rows.

Press Open Preview, and right-click the rows of the table at the top.

1. Yes, as it is drawn
2. No outline
3. Another look: I say what to change

Lean: 1

## Answer

- 2026-12-27T12:56Z option 1: Yes, as it is drawn

## Thread

- 2026-12-26T14:57Z agent, iteration 1: a row's own menu: right-click a row, or press Shift F10
  - the table at the top is live: right-click a selected row, one that is not selected, the empty space below the rows; with several rows selected, right-click one of them
  - the two tables below it hold the menu open: on one row that is not selected, and on three selected rows
  - the selected rows stay yellow while the table's own menu is open, on Linux as on the Mac, although you once asked for the yellow only where the focus is
  - not tried by hand in a window yet: the pictures and the automatic checks are what I have seen
  - your turn: the question on this task, about the outline

## Done when

- [x] A secondary click on a row identifies it by key for the menu. Opening over the header or blank space cannot offer the previous row’s actions. Check after scrolling and reordering.
- [x] Document how the menu relates to selection and keyboard invocation. If a row disappears before the action, the same position cannot silently target another row.

## Log

- 2026-12-26T13:44Z assigned: t642-table-pictures
- 2026-12-26T13:51Z started
- 2026-12-26T13:53Z Read first: nothing in the library knows which row a secondary press is on. The context menu hears the press for all it surrounds, with a point and no row, and the menu key reaches no app.
  - The form is proposed to both coordinators: Table gets no prop; the context menu around it can be asked for its entries by rows, and gives the same rows to the action.
  - Rows are keys: the pressed row alone, or every selected row when it is one of them, or none over the header and below the rows. The selection does not change.
  - It needs a little Rust, so that a row's record can answer a secondary press as it answers a press. Asked before writing it.
- 2026-12-26T13:53Z blocked: the coordinators' word on the form and on the Rust it needs
- 2026-12-26T13:56Z unblocked
- 2026-12-26T13:58Z started
- 2026-12-26T13:58Z The form is accepted by both coordinators, with the Rust it needs. Work begins on kit/t1670-row-menu, cut from kit/t1671-table-heading.
- 2026-12-26T14:11Z Written on kit/t1670-row-menu (0cb8aad5e): ContextMenu and CommandContextMenu take a function of the rows' keys, the table says which rows, the secondary press of a template row carries its record and its point, the menu key and Shift F10 have a name. 512 plain tests and the types pass; the canvas entry is drawn light and dark. A hosted job compiles it and runs the new behavior part.
- 2026-12-26T14:29Z Hosted job gh-51959263617 (0cb8aad5e, arm64): the native part compiles; 457 of the core's tests pass, one failed on the order of two lines in the interface's list. Menus 199 and tables 189 behavior checks pass, one not judged (needs our compositor).
  - The new part failed by its own fault: with a menu open the tree holds the menu alone, so the script could not read the rows. It showed that the menu is about the pressed row and opens at the pointer. Both put right in 38821ab77; gh-51961296125 runs them again, with the pictures.
- 2026-12-26T14:47Z Hosted job gh-51961296125 (38821ab77, arm64): the new part row-menu passes, 36 checks, and 242 of the parts around it. One not judged, which needs our compositor.
  - The pictures stopped at the new entry: its open menu lies over rows that the check measures. Those rows are excepted with the reason in 147c44e84; the same rows are held in the entry's first table. gh-51963395820 runs every picture and the new part three times.
  - Asked the coordinator: may the table keep its accent while its menu is open, and may the owner's Mac compile the branch's module for a try.
- 2026-12-26T14:53Z The coordinator agreed (#11419): the table keeps the accent on its selection while its own menu is open, on Linux too, and the owner is told so in one sentence. One native compile of this branch on the owner's Mac is allowed, for the preview. Then one round for the owner: the outline of the pressed row, the menu for one and for several rows, the accent that stays.
- 2026-12-26T14:57Z preview: canvas kit/t1670-row-menu: Table: a menu for its rows
- 2026-12-26T14:57Z asked: When you right-click a row that is not selected, should that row have an outline while its menu is open? The menu is then about that row alone, and the selected rows stay as they were. The outline says which row that is, so that "Move to Trash" is never a surprise. It goes when the menu closes, and nothing else in the window has a ring meanwhile. A right-click on a selected row draws no outline: the menu is about all the selected rows. Press Open Preview, and right-click the rows of the table at the top. (1: Yes, as it is drawn; 2: No outline; 3: Another look: I say what to change)
- 2026-12-26T14:57Z blocked: the owner's word on the outline (iteration 1)
- 2026-12-26T14:57Z The branch's module is compiled on the owner's Mac (one build, 3 minutes) and the entry drawn with it, light and dark, and looked at: the outline of the pressed row, the menus for one and for three rows, the selection in the accent.
  - The preview is set and iteration 1 is posted, with the outline as a question of its own, lean yes.
  - Not tried by hand in a live window.
- 2026-12-26T14:58Z Hosted job gh-51963395820 (147c44e84, arm64) passed: the new part row-menu three times, 36 checks each, and 1285 picture checks, none failed, none not judged.
  - The entry's dark Linux picture at scale 1 is looked at: as on the Mac.
  - Left: the owner's word on the outline, then the coordinator's full run, which is the first on x86_64.
- 2026-12-26T15:28Z T1671, which this branch stands on, is on main (708ed6aa9). Main is merged here after the owner's word, not before: the merge brings new Rust, and the preview would need another compile on the owner's Mac.
  - Tried without touching the branch: the conflicts are in files this task did not write, but for the changes page.
- 2026-12-27T12:56Z answered: option 1 (Yes, as it is drawn)
- 2026-12-27T13:09Z The owner's word on 2026-12-27, option 1, "Yes, as it is drawn": the outline stays. Next: the piece is brought onto today's version, checked on both processor types, and joined in the next version but one.
- 2026-12-27T13:12Z started
- 2026-12-27T13:12Z Begun on kit/t1670-on-41, cut from the forty-first version. My own changes are carried over as one patch: four places met others, all resolved by hand (key names beside the password field's, the pictures' exceptions, the changes page).
  - Found on the way: a menu's choice now runs a frame after it is made (T1592). If a row of the menu goes in that frame, the choice would still have been carried out; it is not any more.
- 2026-12-27T13:16Z Pushed: kit/t1670-on-41, 4411ee947. Types and the plain tests of components, React, cli, intl and style pass here (207, 226, 99, 61, 42).
  - Added to the check: the table takes the focus from another one, the selection keeps its color under the menu, and a row that goes in the frame a choice waits for is not acted on. A plain test holds that the open menu sends two rows and no other.
  - Four hosted jobs run: checks (gh-52114065852 arm64, gh-52114087616 x86_64) and pictures (gh-52114076952 arm64, gh-52114099188 x86_64). I wait for them until 15:45Z at the latest, then ask the coordinator once. Meanwhile I write the job that puts each fault back.
- 2026-12-27T13:29Z Pictures on x86_64 (gh-52114099188): 1325 checks pass, none fails, none unjudged.
  - I looked at the four of this entry, light and dark at scale 1 and 2: the outline on the row alone, the selection in the accent under both menus, no other ring. As the owner approved it.
- 2026-12-27T13:42Z The faults put back on arm64 (gh-52114197675, gh-52114208187, gh-52114218354): 22 of 27 are seen red by the check, the check passes before and after each round (39 of 39).
  - Five were not seen:
  - Two are gaps of the check, closed now: a selection asked about after the rows were reversed comes in the order shown (row-menu.reversed.the-order-shown), and a selected row gets no outline (in the plain test of the records, since the ring has the selection's own color and no picture can tell).
  - Three were wrongly written faults (one crashed the app, one was put in both tables that are compared, one closed the menu before its own check). They are written again.
  - The four that need the hosted job run again on the new head, once the two checks jobs have ended; the outline one is seen red here.
- 2026-12-27T13:42Z A correction to the entry above: the fault that gives the rows at the same places after a change was seen, by its-row-goes.closes (the menu stayed, about the next row), and the check stopped there before its own line. It is written again so that both are read.
- 2026-12-27T13:49Z Checks on arm64 (gh-52114065852, 4411ee947): types, 2573 plain tests, the interface test and the core's tests pass; row-menu 39 of 39; the tables' and lists' parts 392 pass; the menus' 104; the others 492 pass and 1 fail.
  - The one that fails is the base's: assistive.tree.controls against a stored tree that kit/joint-41-4 has already written again, line for line the difference seen here.
  - shell-menus, menu-blink and a part of kept-focus and edit-menu were not judged: the job had no compositor. They run again with one built in the job (gh-52118117411 arm64, gh-52118128869 x86_64), on the new head 8596ca761, with row-menu. The four faults run in gh-52118138991. I wait for these and for the x86_64 checks (gh-52114087616) until 15:45Z, then one question to the coordinator.
- 2026-12-27T13:53Z Checks on x86_64 (gh-52114087616, 4411ee947): the same counts as on arm64, with the same one failure of the base (assistive.tree.controls).
  - Seen while reading it: focus-dismiss was not judged either, for want of a compositor. It runs with one as soon as the two jobs that build it have shown that this works.
- 2026-12-27T14:05Z With a compositor, on arm64 (gh-52118117411, 8596ca761): shell-menus 29, menu-blink 18, kept-focus 102, edit-menu 33, files-home 74, row-menu 40, all pass, none unjudged.
  - The four faults again (gh-52118138991): three are seen red. The fourth, the order in which rows were selected, was still not seen: my new check asked by the menu key only, and that way has a line of its own. The check now asks both ways, and each way has its fault (4138bd907, a change of the check alone).
  - Two last jobs: focus-dismiss and row-menu on both processors, with those two faults on arm64 (gh-52119963958 arm64, gh-52120003641 x86_64). I wait for them and for gh-52118128869 until 15:45Z.
- 2026-12-27T14:22Z checked: A secondary click on a row identifies it by key for the menu. Opening over the header or blank space cannot offer the previous row’s actions. Check after scrolling and reordering.
- 2026-12-27T14:22Z checked: Document how the menu relates to selection and keyboard invocation. If a row disappears before the action, the same position cannot silently target another row.
- 2026-12-27T14:22Z Done on the branch: kit/t1670-on-41, head 4138bd907, for the forty-second version.
  - The last two jobs pass: focus-dismiss 10 and row-menu 40 on arm64 (gh-52119963958) and x86_64 (gh-52120003641), and the two faults about the rows' order are seen red. Every fault of the list has now been seen red once.
  - Not verified: by hand in a window, on macOS, right to left, a whole workflow run. The report is with the coordinator; no wait of mine is left.
- 2026-12-27T14:22Z Taken for the forty-second version (kit/t1670-on-41, 4138bd907). One small thing more goes in with it: a row menu opened with the keyboard has its first item highlighted, as every other menu opened with the keyboard.
- 2026-12-27T14:22Z The coordinator took the branch and asked for one more commit: a row menu opened with the menu key or Shift F10 has its first item highlighted, as one opened with Space (T1756).
- 2026-12-27T14:25Z Fourth commit, 743d087f0: opened by the menu key or Shift F10 the row menu has its first item highlighted; by the pointer, none. Return alone now chooses in the check.
  - gh-52122524041 (arm64) runs row-menu, the menus' parts, the plain tests and two faults. I wait for it until 15:45Z.
  - Found beside it: two plain tests of the components' package run into each other now and then (a folder one makes and removes while the other reads). Told to the coordinator.
- 2026-12-27T14:34Z Fifth commit, on the coordinator's word: the test of the text colors leaves out the folder that another test makes in apps/ while it runs; both tests use one list now (isWritten, component-structure.mjs).
  - Shown on the Mac: text-colors.test.mjs twenty times while the writing test runs again and again beside it, three at once. Before: 10 of 20 runs fail with ENOENT. After: none of 20.
- 2026-12-27T14:43Z The fourth commit on arm64 (gh-52122524041): row-menu, menus, menu-exit and commands 118 pass, 208 plain tests pass. A highlight by the pointer is seen red by four lines. No highlight by the keys is seen red for the selection by both keys, but not for the menu about no row.
  - That line read an answer left from an earlier part: Return in a menu with nothing highlighted only closes it, and 'new:' was still there. The check now forgets what was done before each key. One more job, and I wait for it until 15:45Z.
- 2026-12-27T14:57Z Done: head d21aa5574. gh-52124630859 (arm64): 118 checks of the menus and the row menu pass, 208 plain tests pass, and without the highlight by the keys three lines are red.
  - The coordinator has my word for the join. No wait of mine is left on this task.
- 2026-12-27T16:37Z All six commits are on the joint tree of the forty-second version (the coordinator, 14:59Z). Nothing is at work here until its run ends.
- 2026-12-27T16:37Z blocked: Waits for the run of the forty-second version, which the coordinator lands
- 2026-12-27T16:40Z done

## Result

On main with the forty-second version (c8de522f3): a table knows the row under the pointer for its menu, by key, also after scrolling and sorting. A right-clicked row that is not selected has an outline while its menu is open (the owner's answer of 2026-12-27).

Not tried by hand, nor on macOS.
