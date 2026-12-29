---
id: T2463
title: Screen reader: an item that cannot be used says so
status: done
owner: t2060-lists
area: kit
created: 2026-12-28
updated: 2026-12-29T03:19Z
---

## Goal

In the icon grid VoiceOver says a file that is still being copied by its name alone. That it cannot be used yet is not said, though the grid passes it on.

Nobody has listened for it in a list or a table, nor with Orca on Linux.

Somebody who does not see the faded icon presses it and nothing happens, without a reason.

Heard in the trial of the icon grid (T2395) on 28 December. It waits until the renderer's part of T2431 is on `main`, since both touch what a reader is told.

## Done when

- [x] It is known what Orca and VoiceOver say of an item that cannot be used, in the icon grid, a list and a table
- [x] Each says that it is unavailable, where the platform has a word for it, and a check holds it

## Log

- 2026-12-28T22:07Z assigned: t2060-lists
- 2026-12-28T23:51Z started
- 2026-12-28T23:51Z Begun: reading what the renderer's two adapters say of a disabled node, then hearing it.
- 2026-12-29T00:16Z VoiceOver, heard in the icon grid, a list and a table: each says "This item is dimmed", in the hint that follows the name, not with the name. That was likely all the trial of the grid missed. Nothing to change on macOS (AXEnabled is false everywhere).
  - Linux: all three items are told without ENABLED and SENSITIVE; a new check holds it (part unavailable, 6/0, gh-52413514790), seen red with aria-disabled taken out (gh-52413944960).
  - Orca 50.3, read from its speech generator and not heard: it says "grayed" for a table's or grid's cell, and its list-item speech has no state word, so in a list it says nothing of it. That is Orca's own. Branch kit/t2463-unavailable afb611fbcf (check and test page only).
- 2026-12-29T00:16Z checked: It is known what Orca and VoiceOver say of an item that cannot be used, in the icon grid, a list and a table
- 2026-12-29T00:19Z In the 68th joint tree (the check and its page). Item 2: Orca's list-item speech has no word for a state; that is Orca's own, nothing of ours is missing, and the item is met by the states being right.
- 2026-12-29T01:59Z blocked: Its last item is in the desktop's 68th build and is ticked when that is on main.
- 2026-12-29T03:19Z checked: Each says that it is unavailable, where the platform has a word for it, and a check holds it
- 2026-12-29T03:19Z done

## Result

An item that cannot be used says so to a screen reader, in the icon grid, a list and a table, where the platform has a word for it.
On main with the desktop's 68th build (fbf812412d), whose whole run was read on arm64, x86_64 and macOS.
