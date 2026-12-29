---
id: T2463
title: Screen reader: an item that cannot be used says so
status: in-progress
owner: t2060-lists
area: kit
created: 2026-12-28
updated: 2026-12-28T23:51Z
---

## Goal

In the icon grid VoiceOver says a file that is still being copied by its name alone. That it cannot be used yet is not said, though the grid passes it on.

Nobody has listened for it in a list or a table, nor with Orca on Linux.

Somebody who does not see the faded icon presses it and nothing happens, without a reason.

Heard in the trial of the icon grid (T2395) on 28 December. It waits until the renderer's part of T2431 is on `main`, since both touch what a reader is told.

## Done when

- [ ] It is known what Orca and VoiceOver say of an item that cannot be used, in the icon grid, a list and a table
- [ ] Each says that it is unavailable, where the platform has a word for it, and a check holds it

## Log

- 2026-12-28T22:07Z assigned: t2060-lists
- 2026-12-28T23:51Z started
- 2026-12-28T23:51Z Begun: reading what the renderer's two adapters say of a disabled node, then hearing it.
