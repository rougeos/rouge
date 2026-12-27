---
id: T1670
title: Table — Open a context menu for the row under the pointer
status: in-progress
owner: t642-table-pictures
area: kit
created: 2026-12-26
updated: 2026-12-27T13:29Z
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

- [ ] A secondary click on a row identifies it by key for the menu. Opening over the header or blank space cannot offer the previous row’s actions. Check after scrolling and reordering.
- [ ] Document how the menu relates to selection and keyboard invocation. If a row disappears before the action, the same position cannot silently target another row.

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
