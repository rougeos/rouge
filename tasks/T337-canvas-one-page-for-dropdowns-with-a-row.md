---
id: T337
title: Canvas: one page for dropdowns, with a row's icon spacing to tune
status: in-progress
owner: dropdowns agent
area: kit
created: 2026-12-21
updated: 2026-12-21T11:07Z
preview: canvas kit/t337-dropdowns: Dropdowns
---

## Goal

The owner, 2026-12-21:

"The dropdowns have disappeared from the canvas app. I want one page for dropdowns, as I'm going to want to tweak the icon spacing."

What was found: nothing was removed, but nothing in the canvas is named a dropdown. The menus are four entries under Components / Menu (Menu, Menu: submenu, Menu bar, Context menu) and two under Components / Select; searching the canvas for 'dropdown' finds none of them.

One page, found under the word the owner uses, that shows every kind of dropdown side by side, and where the spacing of a row's icon can be changed live. It is a design round: the owner tunes the spacing in the focused canvas and says when it is right; only then the values go into the components, with their checks.

## Done when

- [ ] An entry 'Dropdowns' under Components / Menu that the canvas's search finds for 'dropdown', showing open, side by side: a menu with icons on every row, a menu with icons on some rows, a menu with a check column and icons, a submenu, a menu bar's menu, a context menu and an open select
- [ ] Live controls on the page for a row's icon: its size, the gap between icon and label, the inset before the icon, the check column's width, and how rows without an icon line up with rows that have one; today's values are the starting point, shown as numbers
- [ ] The owner's settled values written in the log, in their words
- [ ] After that: the values in the components (every menu, context menu, submenu, menu bar menu and select), pictures and checks, landed

## Log

- 2026-12-21T11:02Z preview: canvas kit/t337-dropdowns: Dropdowns
- 2026-12-21T11:03Z started
- 2026-12-21T11:07Z Branch kit/t337-dropdowns from origin/main, in the agent's worktree.
  - Where today's numbers live: menuList.tsx, one Row for every menu, context menu, submenu, menu bar menu and select list. Row start padding ps-2.5 (10 pt), 4 pt from the surface (mx-1); leading icon slot the size's icon (14 pt at regular, MENU_SIZE), me-2 (8 pt) to the label; the check is a trailing slot 14 pt wide, 12 pt (ms-3) after the shortcut; a row without an icon in a menu with icons keeps an empty slot, so labels line up. select.tsx keeps its label over the trigger with LABEL_INSET (0.5 + 4 + 10).
  - The round's way in: menu-row-tuning.ts in the components (a React context, not exported from the package), read by menuList.tsx and by select.tsx for the inset. Empty everywhere but the Dropdowns page, so every other entry draws as on main. In phase 2 the settled values become the rows' own and the file goes.
  - Entry 'Dropdowns' (Components/Menu, overlays.canvas.tsx): seven dropdowns open at once and five knobs (useKnobs, so kit-canvas knobs sets them too). Type check clean.
