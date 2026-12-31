---
id: T1960
title: Table — Give grouped rows section headings in Files
status: in-progress
owner: t1960-headings
area: kit
created: 2026-12-27
updated: 2026-12-31T01:30Z
waiting: the owner
parent: T1957
preview: canvas kit/t1960-headings: Headings: sidebar and table; Headings: styles side by side
---

## Goal

Files needs headings for groups in the same table (T771, T1957, D553). The Applications sample orders rows by status but has no way to show a heading for each group. A heading must stay out of the app selection and the menu’s action targets.

Use the Apps entry on kit/t771-context as the example. Six installed apps precede Music and Sketchbook, both uninstalled. Sorting by Name Z–A should keep Uninstalled last. Choosing None should give a single list.

Please propose the shared Table support and tell Apps how to use it.

## Thread

- 2026-12-27T05:47Z agent, iteration 1: Table groups: a heading over each group of rows, over Files' Applications (installed, then uninstalled).
  - The first table is the one to try: select an app and press Uninstall, or turn Group by Status off. Beside it, 32 pt against 24 pt headings; 32 is the pick. A heading scrolls away with its rows (it does not stay at the top). It cannot be selected. A context click on it offers nothing.
  - your turn: are the headings right, with the room above the second one?
- 2026-12-31T01:04Z owner: Overall works with 32pt heading.
  - Let's try with smaller text, and let's unify this work with the sidebar heading redesign that we're tracking elsewhere.
- 2026-12-31T01:06Z agent, state: I am drawing it: smaller heading text in the table, and one heading style for the sidebar and the table, with the styles of T2555 to switch between. It comes here as iteration 2.
- 2026-12-31T01:30Z agent, iteration 2: One heading for the sidebar and the table, in five styles to switch between. Press Open Preview.
  - The switch above the window changes both headings at once. The second tab shows all five side by side, light and dark.
  - The row stays 32 pt high, as you said. The text is 12 pt in three of them; Today and More Room keep 13 pt, to compare.
  - Small and Light is too faint to read well: 2.4 to 3.3, where we aim for 4.5 or more. If you like it, I would make its gray stronger.
  - Languages without capitals, such as Korean, look almost like today in Capitals.
  - Only the look was checked so far. The keys, selection and scrolling of the table come after your choice.
  - your turn: Which style? (my pick: Capitals: a heading stops looking like a row at once, and stays readable)

## Done when

- [ ] Show a grouped table with headings that label their rows for readers. Keyboard navigation and selection should move between actual rows. A context click on a heading must never offer an app’s actions.
- [ ] Show what happens when search hides a group and when a row changes status. Keep one set of column widths and a single scroll area. Check both appearances after design approval.

## Log

- 2026-12-27T05:17Z assigned: t1661-expand
- 2026-12-27T05:17Z started
- 2026-12-27T05:18Z Plan sent to kit-coordinator and apps-coordinator: a groupTitle per row, rows in group order.
- 2026-12-27T05:28Z Built on kit/t1960-table-groups (group(row) => key and title, headings as lines of the list, canvas entry 'Table: groups'). A hosted trial and pictures are running.
- 2026-12-27T05:47Z preview: canvas kit/t1960-table-groups: Table: groups
- 2026-12-27T05:48Z Design round posted (iteration 1, 'Table: groups', kit/t1960-table-groups 4f98fac7e).
  - Seen in the trial, on main too: after a press on a table's column header or under its rows, the arrow keys stop working (headless session). Told to kit-coordinator.
- 2026-12-27T05:51Z For Apps' sample: a combined branch kit/t1960-with-row-menu (305c94736) with T1661, T1960, T1671 and T1670. Merged by hand, not type-checked or run.
- 2026-12-27T06:17Z The one FAIL of gh-52064629678 (arrows after a press on a heading) was the trial's mistake, not the table's (T1970). Corrected: gh-52067606497, 21 PASS, 0 FAIL. The design round is unchanged.
- 2026-12-28T12:47Z Handoff: kit/t1960-table-groups at 4f98fac7e9, open only on the owner's answer to iteration 1. Checks, docs and the kit run follow the yes.
- 2026-12-28T14:46Z t2060-lists: not taken to main with the other list rounds. The log and thread show only the agent's iteration 1, with no remark of the owner's on it; told kit-coordinator. kit/t1960-table-groups is as it was.
- 2026-12-31T01:06Z started
- 2026-12-31T01:12Z Iteration 2 prepared on kit/t1960-headings (ac97dbdaa8): T1960's group headings and T2555's five looks merged over today's sidebar and table, one heading in both. 24 pt dropped. Type check and the components package's tests pass; macOS module building on a runner for the pictures.
- 2026-12-31T01:22Z Preview entries 'Headings: sidebar and table' and 'Headings: styles side by side' draw as meant in off-screen pictures, light and dark. A hosted job is taking pictures of the focused canvas itself at the preview's window size.
- 2026-12-31T01:29Z Iteration 2 ready for the coordinator to look at: kit/t1960-headings at 1b500b02ee, entries 'Headings: sidebar and table' and 'Headings: styles side by side'.
  - Looked at in the focused canvas on a hosted runner (gh-52878494137), light and dark, 1440x900: both fit at 100%, the switch changes sidebar and table together.
  - Contrast light/dark: Today, Small and bold, Capitals, More room 5.0/8.7 (sidebar), 5.3/6.9 (table); Small and light 2.4/3.3 and 2.5/3.2.
  - No behaviour checks run yet (phase 1). Nothing posted in the thread, preview not set.
- 2026-12-31T01:30Z kit/t1960-headings now at a0923eed61: one canvas-only fix on top of 1b500b02ee (the 'Table: groups' check box lost its words on today's Checkbox). The two 'Headings:' entries are unchanged since the focused-canvas pictures.
- 2026-12-31T01:30Z preview: canvas kit/t1960-headings: Headings: sidebar and table; Headings: styles side by side
- 2026-12-31T01:30Z Iteration 2 posted at a0923eed61 (kit/t1960-headings), looked at by the coordinator: Capitals in light, all five side by side.
  - Before it lands: the trial's switch goes, the sidebar's heading gives a screen reader its normal name in Capitals, keys, selection, row menus and scrolling are checked, and the branch is brought to the open build.
