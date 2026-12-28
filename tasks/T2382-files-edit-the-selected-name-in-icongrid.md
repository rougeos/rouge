---
id: T2382
title: Files — Edit the selected name in IconGrid and List
status: queued
owner: t777-icon-grid
area: kit
created: 2026-12-28
updated: 2026-12-28T14:40Z
parent: T775
---

## Goal

Files can edit a selected name in Table today (T634). In Large Icons or a column, select Lake.jpg and press Return. The field should open on that name and let the person change it without leaving the view.

IconGrid at d5282ec21 and the current List have no way to give a row or tile the editor that Table accepts. Keep extension handling, conflicts and writes with Files. Kit owns the field, selection, focus and scrolling.

## Done when

- [ ] Give Apps a supported way to edit one name in IconGrid and List. Show an error beside the same item and select the requested part of the name.
- [ ] Check Return, Escape, focus after a rename and the edited item moving or disappearing. Keep other users of both controls unchanged.

## Log

- 2026-12-28T13:01Z The interface is settled, and Apps has it: `edit?: ItemEdit` on IconGrid and List.
  - It is the table's `TableEdit` with `item` in the place of `row` and `column`. All else keeps its name and its meaning.
  - T777 lands first. The look of the field under a large icon is shown to the owner before the checks.
- 2026-12-28T13:02Z assigned: t777-icon-grid
- 2026-12-28T14:15Z Begun, on a branch of its own on top of T777 (kit/t2382-item-edit). The field and its behavior are the table's (cellField.tsx, reactRow); the grid's look goes to the coordinator as a picture first.
- 2026-12-28T14:40Z Built on kit/t2382-item-edit (head 4877c4a05, on top of T777's da25d67b1): edit?: ItemEdit on IconGrid and List, and a canvas entry, "Icon grid: a name being edited" (one to try, and open, refused, long name and list row held still).
  - The look is with the coordinator before the owner sees it. Types clean, node tests 217/0, picture checks pass. Not driven live yet, and no behavior checks: those follow the owner's word on the look.
- 2026-12-28T14:40Z Next, for whoever goes on: after the owner's word on the look, a behavior part for editing in the grid and the list (Return, Escape, focus after, the item moving or gone, the width changing mid-edit, a press elsewhere, refused name), each rule seen red once; then tell Apps. The worktree is build/worktrees/t777-main.
