---
id: T137
title: Menus: press, drag and release in one gesture
status: done
owner: kit coordinator
area: kit
created: 2026-12-18
updated: 2026-12-18T07:32Z
parent: T125
---

## Goal

On a Mac a menu can be used in one gesture: press a title in the menu bar, drag into the menu with the button held, and release on an item to choose it (the same for a pop-up button and a context menu opened by a held press).

Ours does nothing while the button is held: a press acts on release, and the held press stays with the title, which the modal menu then covers.

Found while building menu-bar switching (T125); it did not work before either.

It needs a change in the core (a press that opens an overlay hands the held pointer to it), so it is its own piece of work. Behaviour follows the classic macOS guidelines (D63).

## Done when

- [x] Press on a menu-bar title, drag, release on an item: the item is chosen; release outside: the menu closes (or stays open after a quick click, as on a Mac: the rule written down and checked)
- [x] The same for a select and for a menu button
- [x] A check for each in the behaviour suite; the existing menu checks unchanged
- [x] The workflow run read by the coordinator; landed on main

## Log

- 2026-12-18T04:26Z assigned: kit coordinator
- 2026-12-18T06:00Z started
- 2026-12-18T06:06Z Approach: no core change.
  - A modal opening ends the renderer's held press, so the trigger keeps the press (onTrack, now passed on by pressable), the menu is not modal while the button is held and turns modal on release if it stays open;
  - the trigger hands the menu the press's moves and release in window points, checked against the rows' drawn rects, through the same hover and triangle code.
  - Release rule written in menus.tsx and docs/overlays.md. Context menus not covered: they open on the secondary release (needs a track of the secondary button).
  - Pushed the first cut; remote run started.
- 2026-12-18T06:16Z Remote run 20261218-061627 started to read the gesture checks' lines (the run before passed typecheck and main, menus and desktop with 0 failures).
- 2026-12-18T06:19Z Remote run 20261218-061627 at 1a367b25:
  - all gesture checks pass (menu bar: press-drag-release, across titles, triangle into a submenu, slow click stays, release on a disabled row stays, back on the title stays, release away closes; menu button: press-drag-release, triangle into a submenu, straight down hands over; select: press-drag-release, click stays; context menu: triangle and straight down, without a held press),
  - with every existing menu check.
  - Merged origin/main (clean); pushed for the final workflow run.
- 2026-12-18T06:38Z Run 50239108478 at f7702bef (with origin/main merged): every job passed but behaviour-3 arm64, on materials.follow-first-frame (T135's new timing check: 30 moves, 3 frames drawn where it wants 4; the materials app has no menus; x86_64 passed it; main passed at 77fef2d4).
  - Re-running the failed jobs once.
- 2026-12-18T06:50Z Run 50239108478 at f7702bef (origin/main merged): passed on the re-run of the failed jobs;
  - behaviour-3 arm64 passed materials.follow-first-frame the second time (a timing check from T135, flaky on a loaded runner: 3 frames drawn where it wants 4 the first time). Ready for the coordinator.
  - Not built: a context menu in one gesture (it opens on the secondary button's release; needs a track of that button).
  - Not verified: the feel with a real pointer (the owner's), and that AppKit's release rules match ours exactly (taken from how AppKit's menus behave, not measured in the VM).
- 2026-12-18T06:50Z checked: Press on a menu-bar title, drag, release on an item: the item is chosen; release outside: the menu closes (or stays open after a quick click, as on a Mac: the rule written down and checked)
- 2026-12-18T06:50Z checked: The same for a select and for a menu button
- 2026-12-18T06:50Z checked: A check for each in the behaviour suite; the existing menu checks unchanged
- 2026-12-18T06:52Z Landed on main as 183aa5bb (signed) on run 50239108478, read by the coordinator: 16 of 16 after a re-run of one job whose only failure was the drag branch's timing check materials.follow-first-frame on a loaded runner (3 frames where it wants 4).
  - The files that differ from the tested ones differ only by what main gained since (the switch check). The owner's canvas reloaded it healthy.
  - Not built: a context menu in one gesture.
- 2026-12-18T07:32Z done
- 2026-12-18T07:32Z checked: The workflow run read by the coordinator; landed on main

## Result

Landed as 183aa5bb; main's run 50244869252 passed (every job, both architectures and macOS), read by the coordinator. A context menu in one gesture is not built.
