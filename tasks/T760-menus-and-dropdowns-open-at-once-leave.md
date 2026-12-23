---
id: T760
title: Menus and dropdowns: open at once, leave with the standard exit
status: queued
owner: t291-motion-round
area: kit
created: 2026-12-23
updated: 2026-12-23T11:22Z
---

## Goal

The owner, 2026-12-23, in T291's thread: "For appearing and leaving, yes let's move to the spring. For dropdowns and menus: instant entrance, and standard exit."

Menus, dropdowns and selects have no motion today, so the entrance is already instant. The exit has to be built: a closed menu stays on screen while it fades and takes no press meanwhile.

A menu whose place is taken by another one goes at once, as when moving along a menu bar.

Popovers appear and leave with the spring, as the preview the owner said yes to showed. Tooltips and dialogs stay as they are.

## Done when

- [ ] Menus, submenus, dropdowns and selects open at once and leave with the standard exit, drawn inside the window and as their own surface (T535)
- [ ] A press, a key or a second right-click during the exit acts as if the menu were gone; assistive tools no longer see it
- [ ] A menu replaced by another one (menu bar, submenu) goes at once
- [ ] Reduce Motion: no exit
- [ ] Checks that fail without it, a run read, changes.md, landed
