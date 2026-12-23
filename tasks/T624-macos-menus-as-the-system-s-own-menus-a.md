---
id: T624
title: macOS: menus as the system's own menus (a trial)
status: queued
owner: t535-overlay-surfaces
area: kit
created: 2026-12-23
updated: 2026-12-23T05:36Z
---

## Goal

The owner, 2026-12-22, on the two faults of our own popup menus on macOS (T621): "If macOS support is so annoying, could we use native menus on mac? They're close enough that they should be compatible no?"

Read by the coordinator: they are compatible. A menu of ours is plain data (a label, an icon, a shortcut, disabled, checked, destructive, a submenu, separators, group labels), and the renderer already has a native popup menu on macOS with the same parts, placed over an item as a pop-up button does.

A trial, behind a switch: on macOS, a menu, a context menu and a select's list are shown as the system's own menu. Linux keeps our drawn menus, which are the product's; the canvas on the Mac keeps them too, since that is where the owner judges their design.

## Done when

- [ ] A table: each field of a menu entry and each kind of menu (menu, context menu, menu bar menu, select), what it becomes natively, and what has no native form (our icons as images, a group's label, anything with a custom row)
- [ ] Behind a switch, on macOS: Menu, ContextMenu and Select open the system's menu; a chosen item arrives as the same event as today; the canvas keeps the drawn menus
- [ ] Judged on the hosted macOS job: opens, chooses, a submenu, the press outside is consumed, a Command chord with the menu open; the two faults of T621 gone on this path
- [ ] The owner is asked, with pictures of both, whether macOS takes native menus by default; a decision record follows the answer; T621 is then closed or kept for what is not a menu
