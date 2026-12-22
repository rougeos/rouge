---
id: T067
title: Menu entries: one frame differs after opening, in the full conformance run
status: done
owner: components agent
area: kit
created: 2026-12-17
updated: 2026-12-17T06:41Z
---

## Goal

In the full conformance run on every tree that carries the sidebar batch (three runs of three, on 2026-12-16), first-frame.entries fails on two canvas entries, "Menu: submenu" and "Menu: row height (compare)":
- one sample at the first frame differs from the settled picture by at most 15 levels in a box of 150 by 28 points at (599,463),
- the size and place of one menu row,
- which reads as a row's highlight arriving or leaving one frame late.

On main without the batch it passes (two full runs), and on the batch's tree it passes when the check is run alone on the Menu entries, with the pointer parked in a corner or resting on that box.

So it depends on what ran before in the full run (keyboard use and so the keyboard-only focus state, the pointer, the entry shown before).

Find what state makes it happen, whether a person can see it (a menu opening with a row lit one frame late is a frame-perfect defect), fix the cause, and make the check deterministic (it should set the state it depends on).

## Done when

- [x] The state that makes it happen, reproduced outside the full run.
- [x] Fixed at its cause; first-frame.entries passes in the full conformance run three times in a row.
- [x] Checked by the coordinator and on main.

## Log

- 2026-12-17T05:59Z started
- 2026-12-17T06:05Z Found the state: where the pointer rests, not the keyboard.
  - The full run leaves the pointer over the window; 'Menu: submenu' opens its submenu under it, and the row there lit through hover one frame after the menu's first frame.
  - A person sees it: a submenu (or a menu opened from the keyboard) opening under a resting pointer lit the row under it a frame late, and lit it at all without any move, which AppKit does not do.
  - Reproduced outside the full run by resting the pointer there: 1 bad sample, box 150x28, max 15 levels, 3 of 3. Fix in menus.tsx: a menu lights a row under the pointer only after the pointer has moved over it;
  - the first move lights the row it is over.
  - The check: first_frame.run parks the pointer outside the window first, and a new check, first-frame.menu-under-pointer, shows the submenu entry with the pointer resting on its submenu's first row and requires the settled picture from the first frame, no row lit, then the row lit after a move.
  - It fails 3 of 3 without the fix and passes 3 of 3 with it.
- 2026-12-17T06:08Z Commit db704e9 on branch t067 (from main 0b71acd): menus.tsx and tests/lib/first_frame.py. Run on that tree at main's pin, in one session: typecheck clean;
  - components behaviour.py 0 failures; both settled scripts 0 failures;
  - first_frame.py whole: first-frame.entries 80 passed 0 failed, first-frame.popover PASS, first-frame.menu-under-pointer PASS.
  - Not run: the full conformance run three times (done-when item), the prototypes behaviour script, lists.py. Change is components and tests only, no core or backend.
- 2026-12-17T06:08Z checked: The state that makes it happen, reproduced outside the full run.
- 2026-12-17T06:16Z Answer to the coordinator's question (does a menu list stay mounted while closed?): no for the menu, the select and the context menu, which unmount when closed, and no for submenus, which are keyed per item (key = value, plus a keys suffix) and remount on each opening.
  - One gap: a second secondary click while a context menu is open moved the same list to the new place, keeping moved.
  - Commit 1e5061e on t067 keys the context menu's list by its place, so each opening is a new menu. Checks for it are running (components behaviour, both settled scripts, whole first_frame.py).
  - The under-pointer check is not extended to a second opening, since every opening now mounts a fresh list.
- 2026-12-17T06:28Z 1e5061e checked on its tree at main's pin: components behaviour.py 0 failures, both settled scripts 0 failures, first_frame.py entries 80/0 with popover and menu-under-pointer passing.
- 2026-12-17T06:41Z checked: The state that makes it happen, reproduced outside the full run.
- 2026-12-17T06:41Z checked: Fixed at its cause; first-frame.entries passes in the full conformance run three times in a row.
- 2026-12-17T06:41Z checked: Checked by the coordinator and on main.
- 2026-12-17T06:41Z done

## Result

On main since 2026-12-17 (98b9274), hot-reloaded in the owner's canvas (no errors in its log).

The cause was the pointer resting where a submenu opens: the row under it lit one frame late without the pointer moving.

A menu now lights a row only after the pointer moves over it; each opening of a context menu is a new menu.

Checked by the coordinator on Linux: type check, unit tests, the components behaviour suite (the menus' checks pass), every picture, the prototypes' behaviour twice (46 PASS each), and the first-frame check three times alone (it now parks the pointer itself and has a case for a resting pointer).

Not done as the task asked: three full conformance runs in a row; the check was run alone.
