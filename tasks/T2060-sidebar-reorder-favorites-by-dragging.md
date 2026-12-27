---
id: T2060
title: Sidebar — Reorder Favorites by dragging and open the menu for a particular row
status: in-progress
owner: t2060-sidebar-rows
area: kit
created: 2026-12-27
updated: 2026-12-27T21:09Z
parent: T1690
---

## Goal

The owner in Files T1690, 27 December 2026

“We won't do this with a button, but instead with a context menu. Both to add and remove.”

“We will need re-ordering support. Let's make sure we build dnd support at the kit level.”

With Home selected, open the context menu for Downloads to remove the shortcut. Drag Projects above Documents to change the order. Neither action opens or moves a folder.

Sidebar currently exposes selection, expansion and trailing actions. Files needs the menu to know which row was targeted and an accessible way to reorder. Reuse Kit’s drag support (D233). T1627 concerns dragging between apps.

## Done when

- [ ] Show a row menu for a favorite without opening its folder, including an unavailable folder. Support keyboard use.
- [ ] Show the destination between rows. Reorder inside Favorites only, preserving selection by key. Escape and invalid drops leave order unchanged.
- [ ] Let Apps know which shared controls to use and how to try the Files example.

## Log

- 2026-12-27T20:40Z assigned: t2060-sidebar-rows
- 2026-12-27T20:40Z Handed out in two steps. First the menu of a row, with the outline that is settled (T1670); it lands by itself, since Files waits for it. Then the order by dragging, which the owner sees in the canvas before its checks are written.
- 2026-12-27T20:41Z started
- 2026-12-27T20:41Z Read the code and sent the coordinator a plan for the row menu (step 1) and an outline for reordering (step 2). Waiting for the answer.
- 2026-12-27T20:46Z Step 1 written and pushed to kit/t2060-row-menu (465f1ecf6): the sidebar's rows have their menu, a row can open nothing (isOpenable), with 'row-menu-sidebar' checks. First hosted run started (gh-52169114026); nothing is verified yet.
- 2026-12-27T20:51Z T1690 found a blocking drawing error on 465f1ecf6. Both Files examples fail because Pill varies both $tone and $ring. Badge also varies $dim and $ink by inspection. The scoped types passed. Apps requested a Kit fix for both.
- 2026-12-27T20:54Z Missing, not fixed here: a screen reader has no 'show menu' action for a row (tables too).
  - The renderer offers assistive technology press and focus (and a range's steps), and nothing that reaches a secondary press.
  - Today the menu key or Shift F10 is the way. Not tracked anywhere else that I know of; the coordinator decides whether it becomes a task.
  - Drawn: Files drew its favorites on 3888a8edf, the two-fields-in-one-element error of 465f1ecf6 gone.
- 2026-12-27T21:09Z Hosted run gh-52169850503 on 3888a8edf: typecheck and npm test pass; row-menu, main and lists with no failure; row-menu-sidebar had 4 failures.
  - One real fault: after a menu closed, the ring on a disk that is away went back to the selected row, so a second Menu key was about the wrong row. Fixed in d84c5a56d.
  - One fault of the check: the open menu covered rows the check sampled.
  - Rerun started (gh-52171930074).
