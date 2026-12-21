---
id: T337
title: Canvas: one page for dropdowns, with a row's icon spacing to tune
status: done
owner: dropdowns agent
area: kit
created: 2026-12-21
updated: 2026-12-21T13:33Z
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
- 2026-12-21T11:24Z owner: Let's have an example with icons and only short text. That's the case that looked off to me.
- 2026-12-21T11:24Z agent, state: seen
- 2026-12-21T11:25Z agent, state: working on it: a menu with icons and short labels only, first on the page
- 2026-12-21T11:25Z agent, iteration 2: New, first on the page: 'Icons, short labels', a menu of four rows (File, Folder, Image, Link), each an icon and a short word, no shortcuts.
  - The knobs act on it like the others.
  - One thing it shows that the knobs don't reach: a menu is at least 160 pt wide (its minimum width), so short labels leave a wide empty end. I can add that as a sixth knob if it's part of what looked off.
  - your turn: tune it until it looks right, and say whether you want the minimum width as a knob
- 2026-12-21T11:25Z owner: I think we might need maybe 2 more px between the icon and text?
- 2026-12-21T11:25Z agent, state: seen
- 2026-12-21T11:25Z agent: The 'Icon to label' knob at the top of the page does exactly that, on every dropdown at once: today 8 pt.
  - 2 more points is 10 (drag it to 10); 2 more screen pixels on a Retina display is 9.
  - Try both in the short menu; tell me which, and I'll keep it as the settled gap.
- 2026-12-21T11:26Z owner: Let's go with 9 for now.
- 2026-12-21T11:26Z agent, state: seen
- 2026-12-21T11:26Z agent, iteration 3: Icon to label is now 9 pt on the page (it opens there; the caption says 'today 8'). 'Today's values' still goes back to 8 to compare.
  - The rest is as it was: icon 14, inset 10, check column 14, labels lined up.
  - your turn: anything else on a row (icon size, inset, the check column, rows without an icon, the 160 pt minimum width), or is the design right?
- 2026-12-21T11:26Z owner: Also, the case with checkmark + shorcuts doesn't look good. I don't think we should support both for now.
- 2026-12-21T11:26Z agent, state: seen
- 2026-12-21T11:27Z owner: The shortcuts should be all the way right.
- 2026-12-21T11:27Z agent, state: working on it: the page's menus with checks lose their shortcuts
- 2026-12-21T11:27Z agent, iteration 4: Menus with checks now have no shortcuts on the page: the check-column menu and the menu bar's View. The check sits at the row's end, after the label.
  - How the components keep the two apart (a menu with checks drops its shortcuts, or apps are stopped from giving both) goes to the coordinator for the second phase: the command menus give both today.
  - your turn: does a check menu look right this way, and anything else on a row, or is the design right?
- 2026-12-21T11:28Z owner: You still have bad UI here:
  - Menu bar example: the checkmark is not all the way to the right.
  - Submenu example, shortcuts are not all the way to the right.
- 2026-12-21T11:28Z agent, state: seen
- 2026-12-21T11:28Z agent, state: working on it: one end column for the check and the chevron, and shortcuts to the edge
- 2026-12-21T11:28Z agent, iteration 5: Checks, chevrons and shortcuts now reach the right edge on the page.
  - How: a menu kept one end column for checks and another for submenu chevrons, on every row. Now there is one end column, shared by the check and the chevron, and only on rows that can be checked or have a submenu; any other row's shortcut runs to the edge.
  - Look at the menu bar's View (check at the edge), the submenu's Arrange (shortcuts at the edge, beside the chevrons) and the context menu.
  - Only this page has it for now; other menus change when the design is settled.
  - your turn: right now, or what to change
- 2026-12-21T11:31Z owner: Add a control for the offset of the submenu.
- 2026-12-21T11:31Z agent, state: seen
- 2026-12-21T11:31Z agent, state: working on it: two submenu knobs, its gap from the menu (today 1 pt) and its vertical offset (today 0: first row on its item)
- 2026-12-21T11:33Z agent, iteration 6: Two submenu knobs, on a second line under the others:
  - 'Submenu gap', from the menu's edge to the submenu's: today 1 pt (below zero they overlap, as on the Mac, which overlaps by 5).
  - 'Submenu up or down': today 0, the submenu's first row level with its item; above zero it moves down, below zero up.
  - They act on every submenu on the page (the Arrange example; the others open none).
  - your turn: set them where they look right and tell me the numbers
- 2026-12-21T11:33Z owner: Let's ship the current values: 9 for icon to label, and -4 for submenu gap.
- 2026-12-21T11:33Z agent, state: seen
- 2026-12-21T11:33Z agent: Noted: icon to label 9 pt, submenu gap -4 pt, and the shared end column with shortcuts to the edge. The design round is closed; the landing (the values in every menu, pictures and checks) goes through the coordinator.

## Done when

- [x] An entry 'Dropdowns' under Components / Menu that the canvas's search finds for 'dropdown', showing open, side by side: a menu with icons on every row, a menu with icons on some rows, a menu with a check column and icons, a submenu, a menu bar's menu, a context menu and an open select
- [x] Live controls on the page for a row's icon: its size, the gap between icon and label, the inset before the icon, the check column's width, and how rows without an icon line up with rows that have one; today's values are the starting point, shown as numbers
- [x] The owner's settled values written in the log, in their words
- [x] After that: the values in the components (every menu, context menu, submenu, menu bar menu and select), pictures and checks, landed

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
- 2026-12-21T11:25Z The owner, 2026-12-21T11:24Z: "Let's have an example with icons and only short text. That's the case that looked off to me."
- 2026-12-21T11:25Z Iteration 2: a menu of icons with short labels only (File, Folder, Image, Link), first on the page; asked the owner whether the menus' 160 pt minimum width (min-w-40 in menuList.tsx) should be a knob too.
- 2026-12-21T11:25Z The owner, 2026-12-21T11:25Z: "I think we might need maybe 2 more px between the icon and text?"
- 2026-12-21T11:26Z Settled by the owner, 2026-12-21T11:26Z: icon to label 9 pt (today 8). "Let's go with 9 for now." The page now starts the knob at 9; the other knobs still start at today's values.
- 2026-12-21T11:27Z The owner, 2026-12-21T11:26Z: "Also, the case with checkmark + shorcuts doesn't look good. I don't think we should support both for now."
- 2026-12-21T11:27Z Owner, 2026-12-21T11:26Z, in the thread: 'Also, the case with checkmark + shorcuts doesn't look good. I don't think we should support both for now.' And, on the icon to label gap: 'Let's go with 9 for now.'
  - Coordinator's ruling for phase 2 (the owner's word is that both are not shown together; how is mine): a row that can be checked draws no shortcut. The key itself keeps working, since it belongs to the command, not to the row. Nothing is forbidden in the types, because a command may well have both; the menu simply does not draw the two on one row. Written in the menu's docs, with a check that reads a checkable row with a shortcut and finds none drawn. To confirm with the owner: per row (this ruling) or for a whole menu that has any check.
- 2026-12-21T11:28Z The owner, 2026-12-21T11:28Z: "You still have bad UI here: Menu bar example: the checkmark is not all the way to the right. Submenu example, shortcuts are not all the way to the right."
  - Cause: each trailing column (the check's, the submenu chevron's) is kept for the whole menu, so a check sits before an empty chevron column and a shortcut stops before one.
- 2026-12-21T11:28Z Iteration 5: one end column, shared by the check and the submenu chevron, only on rows that can be checked or have a submenu; other rows' shortcuts run to the edge. Behind the round's context (hasOneEnd), on the page only; in phase 2 it becomes the rows' own layout.
- 2026-12-21T11:31Z The owner, 2026-12-21T11:31Z: "Add a control for the offset of the submenu."
- 2026-12-21T11:33Z Iteration 6: knobs for the submenu's gap (SUBMENU_GAP, today 1 pt) and its vertical offset (today 0), through the round's context; checked by a drawing at 10 and 8, then put back.
- 2026-12-21T11:33Z The design is declared right. The owner, 2026-12-21T11:33Z: "Let's ship the current values: 9 for icon to label, and -4 for submenu gap."
  - Settled remarks, in the owner's words: 11:26Z "Let's go with 9 for now." (icon to label); 11:26Z "the case with checkmark + shorcuts doesn't look good. I don't think we should support both for now."; 11:28Z "Menu bar example: the checkmark is not all the way to the right. Submenu example, shortcuts are not all the way to the right."; 11:33Z the line above.
  - Values for phase 2: icon to label 9 pt (was 8, me-2); submenu gap -4 pt (was 1, SUBMENU_GAP); unchanged: icon 14 pt, inset before the icon 10 pt, check column 14 pt, labels of rows without an icon lined up, submenu vertical offset 0.
  - Layout for phase 2: one end column shared by the check and the submenu chevron, only on rows that can be checked or have a submenu; other rows' shortcuts run to the edge (hasOneEnd on the page). A checkable row draws no shortcut (the coordinator's ruling, per row pending the owner's confirmation).
  - Entry: 'Dropdowns', Components/Menu, kit/packages/components/src/overlays.canvas.tsx; branch kit/t337-dropdowns, commit 4ac4480d (local, not pushed).
  - Also for phase 2 (coordinator, 11:15Z): a 'keywords' entry setting matched by the canvas's filter, 'dropdown' on the six Menu and Select entries; menu-row-tuning.ts goes.
- 2026-12-21T11:33Z checked: The owner's settled values written in the log, in their words
- 2026-12-21T11:34Z Design declared right by the owner (thread, 11:33Z, read in the task file by the coordinator): 'Let's ship the current values: 9 for icon to label, and -4 for submenu gap.' Verification started on the coordinator's word.
  - Phase 2: the values and the one-end layout become the menu list's own (the page's knobs and the tuning context go; the page stays as the Dropdowns page); a row that can be checked draws no shortcut (per row); the canvas's 'keywords' setting with 'dropdown' on the six entries; pictures and behaviour checks; docs.
  - The submenu gap of -4 replaces the point of space the owner asked for on 2026-12-18 (T125); the comments that quote that ask are rewritten to say what replaced it and when.
- 2026-12-21T11:34Z Phase 2 started on the coordinator's word (11:34Z): checks first where behaviour changes, then the values and the layout in menuList, the round's way in removed, pictures, docs, remote suites, push, workflow.
- 2026-12-21T11:36Z Checks first (e430584d, pushed with [skip ci]): submenu 4 pt over its menu (submenu.placement, submenu.gap, context.submenu-gap, submenu.flips-at-edge), menus.shortcut-and-chevron-at-end, menus.check-at-end, menus.checkable-row-no-shortcut (the test app's View gets shortcuts on its checkable rows and a submenu). Remote run 20261221-113621-d3a2 of parts main and menus, expected to fail before the change.
- 2026-12-21T11:42Z The remote machine is not running jobs: at 11:41Z eight runs were queued (the oldest since 11:21Z, from four branches) and none running. Stopped my queued run and started the workflow on the checks-only commit instead (run 50792805424 on e430584d), to see the new checks fail before the change.
  - The change itself is committed locally (d1afcd50): menuList's own spacing (icon to label 9 pt, me-[9px]), SUBMENU_GAP -4 (theme --menu-submenu-gap -4px), one end column, no shortcut on a checkable row; menu-row-tuning.ts and the page's knobs removed; select.tsx back to main's; a 'keywords' entry setting matched by the canvas's filter (with a unit test), 'dropdown' on the Dropdowns page and the six Menu and Select entries; docs (overlays.md, components.md, canvas README).
  - Pictures looked at (snapshot-mac, light and dark at scale 2): Dropdowns, Menu, Menu: submenu, Menu bar, Context menu, Select: open, Select; Prototypes/Desktop 'a menu bar menu open' (unchanged: no submenu or check).
- 2026-12-21T12:01Z Checks seen to fail before the change: workflow run 50792805424 on the checks-only commit e430584d.
  - Failed as meant: submenu.placement, submenu.flips-at-edge, submenu.gap, context.submenu-gap (the 1 pt gap), menus.checkable-row-no-shortcut (Ctrl+1, Ctrl+2 drawn), menus.check-at-end (check drawn to 230, edge 282), menus.shortcut-and-chevron-at-end (undo's shortcut ends 26 pt short of find's chevron).
  - Also failed: the picture check of the Dropdowns page of that commit (its knob lines made it 896 tall in an 860 stage); the change drops the knobs.
  - Pushed the change, 9ded1b59; its workflow run is next.
- 2026-12-21T12:13Z Run 50796112549 on 9ded1b59: its build waited about 9 minutes for a runner (pushed 12:02Z, build started about 12:11Z).
- 2026-12-21T12:35Z Run 50796112549 on 9ded1b59: conformance and behaviour-2 passed (behaviour-2 took 20.5 minutes); behaviour-1 and the pictures failed, on my checks and page, not on the change:
  - The Dropdowns page was 832 tall in its 720 stage (room under the second line); now 720.
  - menus.check-at-end and the chevron in menus.shortcut-and-chevron-at-end: the end column is no node of the accessibility tree, so the checks found nothing; they now read it where it is drawn, by an id on the column (<row>-end).
  - menus.checkable-row-no-shortcut expected the label as a text node; a row's label is its name, so the row must draw no text at all.
  - triangle.{start,end}.diagonal-keeps-submenu judged the submenu's side with no overlap; now with SUBMENU_GAP (the triangle itself held: the submenu stayed and Bottom was chosen).
  - Pushed d371a098 and 4eb2696c; a new run follows.
- 2026-12-21T13:03Z Run 50801937025 on 4eb2696c passed (arm64: unit and pictures, conformance, both behaviour shards).
  - Its Linux picture of the Dropdowns page showed the Edit menu under the View menu: Linux writes shortcuts as Ctrl+Shift+Z, wider than the Mac's symbols. Widened the page's menu columns (300) and stage (1680 by 720); the menus themselves are unchanged.
  - Pushed d44421f7; one more run follows.
- 2026-12-21T13:31Z Phase 2 done, for the coordinator to land: head d44421f7 on kit/t337-dropdowns, run 50806657682 passed (arm64: unit and pictures, conformance, behaviour-1, behaviour-2).
  - Pictures looked at, light and dark, on the Mac and in the run: Dropdowns (new, keyword dropdown); Menu, Menu: submenu and Context menu changed (9 pt from icon to label, the submenu 4 pt over its menu, shortcuts and chevrons at the row's end); Menu bar, Select: open, Select and the prototype's open menu bar menu unchanged (no icons, no shortcut beside a check column).
  - No knob, context or prop of the round is left: menu-row-tuning.ts removed, select.tsx as on main.
- 2026-12-21T13:31Z Landed on main as ce3bf4c9 (branch head d44421f7, run 50806657682 green on arm64; no Rust or architecture-specific file changed; code read by the coordinator; the owner's settlement read in the thread: 'Let's ship the current values: 9 for icon to label, and -4 for submenu gap.').
- 2026-12-21T13:33Z Seen by the coordinator from main (an off-screen render of 'Dropdowns' at ce3bf4c9, light): eight open dropdowns on one page; icons 9 pt from their labels; shortcuts, checks and chevrons ending at one edge; the submenu lying over its menu; no shortcut on a row that can be checked.
- 2026-12-21T13:33Z checked: After that: the values in the components (every menu, context menu, submenu, menu bar menu and select), pictures and checks, landed
- 2026-12-21T13:33Z done

## Result

On main as ce3bf4c9: one 'Dropdowns' page in the canvas (found by 'dropdown'), and the owner's settled values in every menu: 9 pt from icon to label, a submenu 4 pt over its menu, shortcuts, checks and chevrons ending at one edge, no shortcut drawn on a row that can be checked. Seen by the coordinator from main.
