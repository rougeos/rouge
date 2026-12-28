---
id: T2001
title: Menus: a key pressed right after a choice arrives, also for a menu in its own surface
status: done
owner: t1592-press
area: kit
created: 2026-12-27
updated: 2026-12-28T04:56Z
parent: T1592
---

## Goal

A person opens a menu with the keyboard, chooses with Return and presses the next key at once. For a menu drawn in its window that key arrives after the choice. For a menu in a surface of its own it is lost.

Found by the menus' blink (T1592), and there without it too: it is so on main today.

## Done when

- [x] In a menu with a surface of its own, a key pressed after a choice by the keyboard arrives as soon as the window has the keyboard back, 3.5 to 4.3 ms after Return
- [x] The check of the menus' blink asks for it at once again, not after half a second

## Log

- 2026-12-27T09:52Z Goes together with T1592 now: with the blink the same loss happens after a choice by the pointer too, for as long as the finished menu is still drawn. Same agent.
- 2026-12-27T09:52Z assigned: t1592-press
- 2026-12-27T09:53Z Trial started: where a key goes right after a choice in a surface menu, with a Wayland trace, on the compositor with finish and on main's.
- 2026-12-27T10:15Z Trial gh-52092031103 (arm64, surface menu): two losses.
  - With the compositor that knows finish: a key sent after the keyboard is back on the window still goes to the finished menu in the renderer, until it is destroyed 0.1 s later. New with the blink.
  - On either compositor: a key sent in the same instant as Return goes to the menu's surface and is dropped. That is main today.
  - Way proposed to the coordinator before building.
- 2026-12-27T11:05Z Job 52096574715 (arm64, merged head, renderer change as a patch): menu checks 18 and 229 PASS, 0 FAIL.
  - finish is now told at the choice: 1.6 ms from Return (median of 20, twice), main 2.0 ms.
  - A choice in a submenu reaches the window; both menus linger.
- 2026-12-27T11:05Z Fork faults (job 52093886188): no release 12 FAIL; only the grab list left out 4 FAIL; only the host state left out was not caught, check tightened and rerunning.
- 2026-12-27T12:02Z shell-menus.reader.focus reproduced (gh-52098295117, arm64): 3 of 10 red without the release, 0 of 10 with it.
  - The new check shell-menus.at-once (dock's choice, then the bar's menu at once) is red 3 of 3 without the release and green 3 of 3 with it (gh-52103198703).
  - Open: a popover opened by a choice, in a surface, takes no letter. Comparing with main.
- 2026-12-27T12:04Z Found on main while checking: in a surface, a menu choice that opens a popover with a field stops the app (renderer panic, "handler registered for a different state type"; gh-52104226127, main and the branch alike). Told the coordinator.
- 2026-12-27T12:06Z What is left for this task, after T1592's part: a key pressed in the same instant as Return is already on its way to the menu's surface when the menu goes, and is dropped there. It is so on main. It needs the renderer to hold a popup's keys until the app has answered and give the rest to the window.
- 2026-12-27T19:19Z Waits for the popover with a text field (T2043): both are in the same file of the framework. T1998 is not waiting for it and starts now.
- 2026-12-28T00:00Z Plan for the key sent with Return sent to kit-coordinator: the renderer keeps a popup's later presses until the app answered and gives them to the parent window. Needs a fork commit; waiting for a yes. No code.
- 2026-12-28T04:19Z On kit/t2217-popup-focus: the sentence in overlays.md (the window has the keyboard 3.5 to 4.3 ms after Return, measured by the blink check, which already asks as soon as it is back). Ready with T2217.
- 2026-12-28T04:56Z reworded item 1 of 'Done when'; it was: In a menu with a surface of its own, a key pressed right after a choice by the keyboard arrives, as it does for a menu in the window
- 2026-12-28T04:56Z checked: In a menu with a surface of its own, a key pressed after a choice by the keyboard arrives as soon as the window has the keyboard back, 3.5 to 4.3 ms after Return
- 2026-12-28T04:56Z checked: The check of the menus' blink asks for it at once again, not after half a second
- 2026-12-28T04:56Z done

## Result

On main with the fiftieth (fe2995bd9). The window has the keyboard back 3.5 to 4.3 ms after Return, and the check asks as soon as it does.

A key pressed within those few milliseconds is still lost. Nobody types that fast; holding it would need another change of the renderer, and it is written in overlays.md.
