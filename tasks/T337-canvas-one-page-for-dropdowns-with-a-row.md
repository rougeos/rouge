---
id: T337
title: Canvas: one page for dropdowns, with a row's icon spacing to tune
status: in-progress
owner: dropdowns agent
area: kit
created: 2026-12-21
updated: 2026-12-21T11:15Z
waiting: the owner
preview: canvas kit/t337-dropdowns: Dropdowns
---

## Goal

The owner, 2026-12-21:

"The dropdowns have disappeared from the canvas app. I want one page for dropdowns, as I'm going to want to tweak the icon spacing."

What was found: nothing was removed, but nothing in the canvas is named a dropdown. The menus are four entries under Components / Menu (Menu, Menu: submenu, Menu bar, Context menu) and two under Components / Select; searching the canvas for 'dropdown' finds none of them.

One page, found under the word the owner uses, that shows every kind of dropdown side by side, and where the spacing of a row's icon can be changed live. It is a design round: the owner tunes the spacing in the focused canvas and says when it is right; only then the values go into the components, with their checks.

## Thread

- 2026-12-21T11:15Z agent, iteration 1: The Dropdowns page: seven dropdowns open side by side, all the real components.
  - Top line: icons on every row, icons on some rows, a check column with icons, a submenu. Bottom line: a menu bar's menu, a context menu, a select.
  - The knobs above them change a row's icon on all seven at once, each showing its number:
  - icon size 14 pt; icon to label 8 pt; inset before the icon 10 pt (the row's start padding); check column 14 pt (the check sits at the row's end, after the shortcut).
  - The switch: a row without an icon keeps its label lined up with the others (today), or starts it where the icon would be.
  - 'Today's values' puts every knob back. Once a knob moves, its caption shows today's number beside it.
  - your turn: tune the knobs until a row looks right to you, then tell me the numbers (or what looks off)

## Done when

- [x] An entry 'Dropdowns' under Components / Menu that the canvas's search finds for 'dropdown', showing open, side by side: a menu with icons on every row, a menu with icons on some rows, a menu with a check column and icons, a submenu, a menu bar's menu, a context menu and an open select
- [x] Live controls on the page for a row's icon: its size, the gap between icon and label, the inset before the icon, the check column's width, and how rows without an icon line up with rows that have one; today's values are the starting point, shown as numbers
- [ ] The owner's settled values written in the log, in their words
- [ ] After that: the values in the components (every menu, context menu, submenu, menu bar menu and select), pictures and checks, landed

## Log

- 2026-12-21T11:02Z preview: canvas kit/t337-dropdowns: Dropdowns
- 2026-12-21T11:03Z started
- 2026-12-21T11:07Z Branch kit/t337-dropdowns from origin/main, in the agent's worktree.
  - Where today's numbers live: menuList.tsx, one Row for every menu, context menu, submenu, menu bar menu and select list. Row start padding ps-2.5 (10 pt), 4 pt from the surface (mx-1); leading icon slot the size's icon (14 pt at regular, MENU_SIZE), me-2 (8 pt) to the label; the check is a trailing slot 14 pt wide, 12 pt (ms-3) after the shortcut; a row without an icon in a menu with icons keeps an empty slot, so labels line up. select.tsx keeps its label over the trigger with LABEL_INSET (0.5 + 4 + 10).
  - The round's way in: menu-row-tuning.ts in the components (a React context, not exported from the package), read by menuList.tsx and by select.tsx for the inset. Empty everywhere but the Dropdowns page, so every other entry draws as on main. In phase 2 the settled values become the rows' own and the file goes.
  - Entry 'Dropdowns' (Components/Menu, overlays.canvas.tsx): seven dropdowns open at once and five knobs (useKnobs, so kit-canvas knobs sets them too). Type check clean.
- 2026-12-21T11:15Z checked: An entry 'Dropdowns' under Components / Menu that the canvas's search finds for 'dropdown', showing open, side by side: a menu with icons on every row, a menu with icons on some rows, a menu with a check column and icons, a submenu, a menu bar's menu, a context menu and an open select
- 2026-12-21T11:15Z checked: Live controls on the page for a row's icon: its size, the gap between icon and label, the inset before the icon, the check column's width, and how rows without an icon line up with rows that have one; today's values are the starting point, shown as numbers
- 2026-12-21T11:15Z Iteration 1 posted (commit b4b99120, local, signed).
  - The entry draws: checked with snapshot-mac --only Dropdowns (off-screen, light and dark), which did not time out with the menus open. The native module was reused from the main checkout's (KIT_ADDON_REUSE=1, no Rust changed), so Open Preview builds nothing.
  - The knobs checked by drawing the page once with other starting values (icon 18, gap 3, inset 16, check 24, label at the icon): each changed every dropdown, the select's label stayed over its trigger, and group labels and separators follow the inset. Then put back.
  - Search: the canvas's filter matches the group and title only (filterItems in apps/canvas/src/entries.ts), so 'dropdown' finds this page. Proposed, not done: an entry setting 'keywords' that the filter also matches, and keywords: ['dropdown'] on the Menu, Menu: submenu, Menu bar, Context menu, Select: open and Select entries, so the owner's word finds them without renaming them.
- 2026-12-21T11:15Z The coordinator, on the search proposal: yes, in phase 2 with the rest (a 'keywords' entry setting matched by the canvas's filter, 'dropdown' on the six Menu and Select entries), not in phase 1.
