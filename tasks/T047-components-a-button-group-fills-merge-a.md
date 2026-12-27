---
id: T047
title: Components: a button group (fills merge, a small separator between)
status: done
owner: kit coordinator
area: kit
created: 2026-12-17
updated: 2026-12-23T19:12Z
parent: T028
---

## Goal

The owner (T028, 2026-12-16): "we might also want to support button groups, where the fills merge and a small separator is added."

A group of buttons or icon buttons drawn as one filled shape with a thin separator between its members, as the grouped toolbar buttons of classic macOS (back and forward, the view switcher).

Built as a component and shown in the canvas beside separate buttons, in a toolbar; the Files prototype's back/forward pair is the first candidate.

Queued behind the window design tasks and the sidebar fix.

## Done when

- [ ] A ButtonGroup component: one continuous outer shape, a separator between members, each member pressed on its own, keyboard and accessibility as separate buttons, the three control sizes.
- [ ] A canvas entry showing it beside separate buttons in a toolbar; the owner has seen it.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-23T19:12Z done

## Result

On main since 2026-12-18 as JoinedButtons (8adea6a46, T126; its separators 5b1e0be22, T157), judged by the owner there. Read in T982.
