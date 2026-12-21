---
id: T125
title: Menus, selects, context menus and tooltips: the small item size everywhere, and menu-bar switching
status: done
owner: menus agent
area: kit
created: 2026-12-18
updated: 2026-12-18T05:24Z
---

## Goal

The owner, 2026-12-18:
- "On desktop with the top bar, we still have drop downs that don't have the right item size. All the drop downs now should have the smaller item size that we decided on that is aligned with the regular control size. And also for the items in the menu bar,
  - when moving from one menu item to the other, if the menu is open, it should stay open and as if we had clicked on the other item, like on macOS."
- "Same feedback for the select. The select should be over the trigger, like on macOS, with the items having the small drop down style so that they match the select size."
- "And same feedback for context menus, they should use the small size."
- "for context menus and drop downs in general that have shortcuts, I think the shortcuts should be a little bit lighter, the font, using one of our standard tokens."
- "For our submenus, I think they should be just a few pixels farther away from the item that opened them. Maybe have like one pixel in between."
- "I think the tooltips are also too big... the tooltips should align their size on the regular control size, and we can probably keep the shortcut keys the same size that they are right now."

## Done when

- [x] Each point made, with a check or a picture that holds it
- [x] Shown in the canvas; the workflow run read by the coordinator; landed on main

## Log

- 2026-12-18T02:03Z started
- 2026-12-18T02:07Z Read the menus, overlays, select, tooltip and desktop menu bar code. Plan: menu rows from the regular control size (24 pt) everywhere, rowSize removed;
  - a select's rows follow its trigger's size and open over it by default;
  - MenuBar component (switch on pointer and Left/Right) for the desktop prototype, with live hit areas over the titles inside the open menu's overlay (no Rust change);
  - shortcuts tertiary; submenu 1 pt gap; tooltip on the regular metrics.
- 2026-12-18T02:22Z Pushed kit/t125 (3 commits). Remote run of the parts main, menus, prototypes, settled, prototypes-settled plus typecheck and npm test: 0 failures.
  - New part 'menus' (replaces 'menus24', shard 1): menu bar switching by pointer and keys, one row size over 12 surfaces, select over its trigger (within 0.5 pt at scale 1) and at both window edges, submenu gap, tooltip size.
  - No Rust change.
- 2026-12-18T02:35Z Workflow run 50208824382: behaviour (all three shards), unit and the macOS build green on both architectures;
  - pictures failed on four canvas entries whose stage was too small for the longer notes (fixed, pushed again).
- 2026-12-18T02:56Z Pictures job: the alignment checks measured a menu bar's other titles under an open menu's shadow and a window's controls under another window;
  - checks.mjs now leaves out what an open popup covers or shadows (12 pt), and the desktop's open-menu entry shows the Files window alone. Pushed.
- 2026-12-18T03:11Z The snapshot's tree has no overlays, so the shadow rule could not see the menu;
  - checks.mjs now leaves out the collapsed popup triggers beside an expanded one (measured closed in the entries where none is open). Pushed.
- 2026-12-18T03:51Z Workflow run 50215182481 on 3e6c3beb44: passed, all 16 jobs, both architectures.
  - Behaviour arm64: 221 + 111 + 248 PASS, 0 FAIL, 0 KNOWN (shard 1's suite 211 s; its job's 22m37s was spent outside the tests).
  - Pictures before (main run 50200771421) and after (this run) under build/t125/ in the main checkout. Done on my side; for the coordinator to review and land.
- 2026-12-18T03:51Z checked: Each point made, with a check or a picture that holds it
- 2026-12-18T03:57Z Coordinator: read run 50215182481 on kit/t125 (16 of 16) and the report; looked at the menu bar and the open select in its pictures.
  - Stacked with T126 and the reorganization's launcher package on kit/land38 on current main (one import line in the prototypes' checks kept from both sides; the menus build line moved to the launcher's new path);
  - the stack rendered off-screen on the Mac's renderer from the landing worktree: 103 entries, 0 failed; the desktop with Files' File menu open and the Files window looked at.
  - Lands when the stack's run is read. Shortcuts in the tertiary tone measure 2.1:1 in light and 2.7:1 in dark (they were about 5:1): told to the owner, with the option of a tone between the two.
  - Press, drag and release in one gesture is its own task. D62's record gets a refinement for the 24 pt rows when this lands.
- 2026-12-18T05:04Z Landed on main (the stack ending at 47735a7b), on run 50226140545 of the same code, all 16 jobs passed, read by the coordinator.
  - The owner's canvas rebuilt from main (the renderer's pin moved to 5132c7e for T134) and reopened: 141 entries, every file loaded.
  - Rendered from main on the Mac's renderer, 133 entries, 0 failed, and the coordinator looked at this work's entries. Done is marked when main's own run has passed.
- 2026-12-18T05:04Z The design-language record carries the change: D62, refinement of 2026-12-18 (every menu row 24 pt, reversing the 28 pt row; the select over its trigger; menu-bar switching; lighter shortcuts; the submenu's 1 pt; tooltips 24 pt).
- 2026-12-18T05:24Z checked: Shown in the canvas; the workflow run read by the coordinator; landed on main
- 2026-12-18T05:24Z done

## Result

On main in the stack ending at 47735a7b; main's own run 50228891487 on it read by the coordinator: 16 jobs passed (the two image jobs skipped).

The owner's canvas rebuilt and reopened from main; the entries rendered from main on the Mac's renderer and looked at.

The design-language record carries the menu rules (D62, refinement of 2026-12-18).

Follow-ups: the safe triangle towards a submenu (T141), menus in one gesture (T137).
