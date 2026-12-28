---
id: T2382
title: Files — Edit the selected name in IconGrid and List
status: done
owner: t2382-name-edit
area: kit
created: 2026-12-28
updated: 2026-12-28T20:06Z
parent: T775
preview: canvas kit/t2382-item-edit: Icon grid: a name being edited
---

## Goal

Files can edit a selected name in Table today (T634). In Large Icons or a column, select Lake.jpg and press Return. The field should open on that name and let the person change it without leaving the view.

IconGrid at d5282ec21 and the current List have no way to give a row or tile the editor that Table accepts. Keep extension handling, conflicts and writes with Files. Kit owns the field, selection, focus and scrolling.

## Thread

- 2026-12-28T16:03Z agent, iteration 1: Renaming a file in its place, in large icons and in a list: ready for you to look at, whenever you like
  - in the preview, try the grid at the top: select an item and press Return. Below it: a name being edited, a refused name, a long name, and a list row
  - the first opening may take a few minutes while it builds
  - your turn: yes, or what to change. It ships in its present form meanwhile

## Done when

- [x] Give Apps a supported way to edit one name in IconGrid and List. Show an error beside the same item and select the requested part of the name.
- [x] Check Return, Escape, focus after a rename and the edited item moving or disappearing. Keep other users of both controls unchanged.

## Log

- 2026-12-28T13:01Z The interface is settled, and Apps has it: `edit?: ItemEdit` on IconGrid and List.
  - It is the table's `TableEdit` with `item` in the place of `row` and `column`. All else keeps its name and its meaning.
  - T777 lands first. The look of the field under a large icon is shown to the owner before the checks.
- 2026-12-28T13:02Z assigned: t777-icon-grid
- 2026-12-28T14:15Z Begun, on a branch of its own on top of T777 (kit/t2382-item-edit). The field and its behavior are the table's (cellField.tsx, reactRow); the grid's look goes to the coordinator as a picture first.
- 2026-12-28T14:40Z Built on kit/t2382-item-edit (head 4877c4a05, on top of T777's da25d67b1): edit?: ItemEdit on IconGrid and List, and a canvas entry, "Icon grid: a name being edited" (one to try, and open, refused, long name and list row held still).
  - The look is with the coordinator before the owner sees it. Types clean, node tests 217/0, picture checks pass. Not driven live yet, and no behavior checks: those follow the owner's word on the look.
- 2026-12-28T14:40Z Next, for whoever goes on: after the owner's word on the look, a behavior part for editing in the grid and the list (Return, Escape, focus after, the item moving or gone, the width changing mid-edit, a press elsewhere, refused name), each rule seen red once; then tell Apps. The worktree is build/worktrees/t777-main.
- 2026-12-28T14:41Z assigned: t2382-name-edit
- 2026-12-28T14:41Z Kit coordinator: the picture is right to go on with (the field in the name's place, the error under it, the row in a list). It ships as it is and the owner can judge the look later. t2382-name-edit takes it from here: driven live, its behavior checks, then the 64th build.
- 2026-12-28T14:41Z started
- 2026-12-28T14:42Z Merged main (with the 62nd build) into kit/t2382-item-edit: main's content, with this task's own change on top; in List the row gained main's sidebar form in the one function that draws it. Component types clean, node tests 237/0.
- 2026-12-28T14:45Z Wrote the behavior part item-edit (grid, list and a sidebar's list under our compositor) and its app; 51202ca40. First hosted run of it with the table's, lists', grid's and sidebar's parts: gh-52318414642.
- 2026-12-28T15:34Z Found: a show of a row React draws did nothing (its slot is keyed by the element, not the record), so an edit of an item out of view opened no field, in the grid, the list and the table. Fixed in kit/crates/backend-rune (a07f9bdcc); checks added for it, for moving keys in the field, for the reason just out of view and a removal while away. Runs: gh-52327196319 (all parts, clippy) and gh-52327224469 (faults).
- 2026-12-28T16:01Z The show repair brings the row into view; the field then had no focus (the table too): fixed by focusing once shown (d74596e8d), main's 63rd content merged (8f2aa4d65). Runs on this head: gh-52331923304 (all parts, clippy), gh-52331886274 (without the Rust repair), gh-52331950652 and gh-52331983447 (faults).
- 2026-12-28T16:03Z preview: canvas kit/t2382-item-edit: Icon grid: a name being edited
- 2026-12-28T16:35Z A press on a far row with a refused name left the field without the focus (grid, list, table): the row is now brought back first (1f9c61b76). Final runs: gh-52338225628 (all parts, clippy) and gh-52338309199 (faults).
- 2026-12-28T17:02Z Final runs on 1f9c61b76 (base 8f2aa4d65), both with one red case: gh-52338225628 (new part 94/1, others 709/1, clippy clean) and gh-52338309199 (5 faults caught, 2 missed).
  - Red: with the edited item scrolled far out of view, a press on another item is not heard by the field in the grid or the table (no commit); the list's passes. The field keeps its draft. The table's part was not run on main, only read: the path is the renderer's, which this branch does not change.
  - Missed: the focus going back when the field goes (no check turns red without it), and focus-once-shown after a refusal in the list (the row is still built there).
  - Not on the 64th unless the coordinator says so.
- 2026-12-28T17:05Z For the 65th (coordinator): a press elsewhere now ends an edit whose field is not drawn, by the control's own focus, one rule in useEditedRow for grid, list and table (e45f72362). Trial run gh-52343542397: the new cases, the focus handed back removed, and the table with main's components.
- 2026-12-28T17:23Z A name accepted or refused and then pressed away from, with the field out of view: the control's own focus now ends the edit, in grid, list and table. Head 40c0ef50c on main 642944739.
  - Trial gh-52343542397: item-edit 150 pass, 0 fail; the same without our hand-back of focus also 150/0, so that code is removed (the core does it).
  - Main's table had the far-press fault too, by a run: pressed another row, refusals 0, commits none.
  - Final proof started on 40c0ef50c: gh-52346769309 (all parts), gh-52346796541 and gh-52346823126 (faults).
- 2026-12-28T17:51Z On 40c0ef50c: all parts green (item-edit 101, others 711, clippy 0; gh-52346769309), faults seen red (gh-52346796541, gh-52346823126).
  - The list's own far press was not checked: removing its onFocus reddened nothing. Added a far-press check with 200 items, head 6fbcadac6, run gh-52351742189.
- 2026-12-28T18:03Z What each control does with an open edit, the same in grid, list and table (by runs, under our compositor on x86_64):
  - Return and Tab commit once. Escape cancels. A press elsewhere commits once; kept, the press then acts; refused, it selects nothing and the field is back with its reason, also from far out of view.
  - A moved, resized or scrolled item keeps its field, draft and focus. A removed item: the edit ends, nothing is committed, the arrows move the selection. An edit of an item out of view brings it into view.
  - Differences: a press on the grid's empty ground clears its selection, a list's does not; the table's edit is of a cell.
  - Last run gh-52351742189 (6fbcadac6): item-edit 107 passed, 0 failed; the list's onFocus removed: red.
  - Not observable by any check: the control claiming only Escape while editing (EDITING_KEYS, as main's table), which would matter only before the field has the focus.
- 2026-12-28T18:19Z First-frame red of the edit's canvas entry: main's grid draws nothing until it knows its width, and the refused reason lay outside the boxes declared as moving. Nothing a person sees as a flash.
  - T2395 removes the cause: its run gh-52350270446 judged the entry unmasked, 13 passed, 0 failed at both scales.
  - Fallback without T2395, only if it misses the 65th: kit/t2382-stills-2 (d65ef498a), gh-52355413566 green at both scales.
- 2026-12-28T19:56Z checked: Give Apps a supported way to edit one name in IconGrid and List. Show an error beside the same item and select the requested part of the name.
- 2026-12-28T19:56Z checked: Check Return, Escape, focus after a rename and the edited item moving or disappearing. Keep other users of both controls unchanged.
- 2026-12-28T19:56Z done
- 2026-12-28T20:06Z Correction to what I logged and told the coordinator: my hosted runs of this task were arm64, not x86_64.

## Result

On main with the 65th build (3d698d72c). A name is edited where it stands in a list and an icon grid, as in a table.
