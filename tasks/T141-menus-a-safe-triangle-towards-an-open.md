---
id: T141
title: Menus: a safe triangle towards an open submenu
status: done
owner: menus agent
area: kit
created: 2026-12-18
updated: 2026-12-18T06:43Z
parent: T125
---

## Goal

The owner, 2026-12-18: "For submenus in dropdowns and context menus, let's make sure we use the triangle technique to keep the hit zone when move the pointer from the item to an item in the submenu."

Today a pointer that leaves the parent row diagonally towards the submenu crosses the rows below it, which take the highlight and close the submenu.

The technique: while a submenu is open, the triangle between the pointer and the submenu's two near corners is a safe zone; a pointer moving inside it keeps the submenu open and does not move the highlight.

## Done when

- [x] With a submenu open, the pointer can travel diagonally from its parent row to any row of the submenu, across the sibling rows, without the submenu closing or the highlight moving;
  - in menus, menu buttons, menu-bar menus and context menus; for a submenu opening on either side
- [x] A pointer that stops or leaves the triangle behaves as before (the row under it takes the highlight and its own submenu opens) with no added delay outside the case;
  - stated how long a pause inside the triangle is tolerated, and where that value comes from
- [x] Behaviour checks drive the diagonal path, the path that leaves the zone, and the pause; keyboard behaviour unchanged
- [x] Nothing specific to the renderer in the component; the workflow run read by the coordinator; landed on main; tried in the canvas

## Log

- 2026-12-18T05:09Z started
- 2026-12-18T05:12Z Built: the triangle's apex follows the pointer until it is over another row, then moves only on judged moves (4 pt or more) inside the triangle; any crossed row (disabled ones too) waits;
  - a move out hands over at once, a stop hands over after 450 ms (the AppKit measurement from the VM, 420 to 500 ms).
  - Checks in the menus part: diagonal on both sides, straight down, pause, nested, no delay without a submenu, keys. Pushed ebfe8b6e.
- 2026-12-18T05:21Z First remote run: a single jump straight down waited 450 ms (the apex had followed the pointer onto the new row before its hover arrived), and the checks read a 'highlighted' state the tree does not carry.
  - Fixed: the move that brought the pointer onto a row is judged from the point before it; the checks read the submenus instead. Re-running.
- 2026-12-18T05:32Z Remote run 20261218-052747-fb28 at 4fd787b5: main and menus parts pass, 0 failures (typecheck passed in the run before). Waiting on the workflow.
- 2026-12-18T05:41Z Run 50232412938 at 4fd787b5: everything passed but the pictures (the submenu canvas entry's longer note reached past its stage). Stage made taller, note reworded; pushed 46d771a5, waiting on its run.
- 2026-12-18T05:59Z Run 50234198151 at 46d771a5 passed, all jobs on both architectures.
  - Ready for the coordinator; not verified: the feel with a real pointer (the owner's), and context-menu and menu-bar submenus are covered by the shared MenuList, not by a check of their own.
  - The pause stays 450 ms, from the AppKit measurement already recorded (420 to 500 ms); not measured again.
- 2026-12-18T06:00Z Landed on main as a signed commit; run 50234198151 on the branch read by the coordinator, 16 of 16 jobs; the landed files equal the tested ones; the owner's canvas reloaded it without a restart.
  - The feel with a real pointer is the owner's to judge, in the entry "Menu: submenu".
- 2026-12-18T06:43Z checked: With a submenu open, the pointer can travel diagonally from its parent row to any row of the submenu, across the sibling rows, without the submenu closing or the highlight moving;
  - in menus, menu buttons, menu-bar menus and context menus; for a submenu opening on either side
- 2026-12-18T06:43Z checked: A pointer that stops or leaves the triangle behaves as before (the row under it takes the highlight and its own submenu opens) with no added delay outside the case;
  - stated how long a pause inside the triangle is tolerated, and where that value comes from
- 2026-12-18T06:43Z checked: Behaviour checks drive the diagonal path, the path that leaves the zone, and the pause; keyboard behaviour unchanged
- 2026-12-18T06:43Z checked: Nothing specific to the renderer in the component; the workflow run read by the coordinator; landed on main; tried in the canvas
- 2026-12-18T06:43Z done

## Result

On main as 3ed85ab3; main's run 50236785100 (on the later 906ab854, which contains it) passed.

The diagonal path, the path that leaves the zone and the pause are driven by the behaviour checks; the canvas reloaded it healthy.

The coordinator cannot move a pointer in the owner's canvas, so the feel is the owner's to judge.
