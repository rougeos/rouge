---
id: T1617
title: Kit: a press right after Escape is sometimes swallowed beside a menu in its own surface
status: in-progress
owner: t1584-lost-key
area: kit
created: 2026-12-26
updated: 2026-12-26T18:32Z
---

## Goal

A press made right after Escape closes a menu in a surface of its own is sometimes swallowed when the app is slow to answer: in 7 to 8 of 100 tries of slow-press.surface-escape.

It fails safe: nothing is pressed that should not be. Only a window's menu in a surface of its own has it, which is off by default.

Likely the popup's Escape and the window's press being read from two queues, the press judged first. Not proven: 100 traced tries (gh-51939705589, with the Wayland log on) all had the Escape first and all passed. Until then the case prints KNOWN in test/slow_press.py.

## Done when

- [ ] A trace of a swallowed press shows the cause
- [ ] slow-press.surface-escape passes 100 of 100 and the KNOWN is gone

## Log

- 2026-12-26T17:24Z Both cases a hundred times on x86_64 with nothing else on the machine (gh-51980485408): after Escape 100 of 100, after choosing an item 100 of 100. So a lost press needs a busy machine.
  - A run of the apps' branch lost one of five after choosing an item (run 51974696766, x86_64), the neighbour of the case known here. Same shape: the menu closes and the press goes with it, nothing is pressed that should not be.
  - The next trial runs both cases beside a load, as the parts of a run have it.
- 2026-12-26T17:40Z Found how to see it: on x86_64 with five busy programs beside the check, a hundred tries of each case (gh-51982203102).
  - After Escape 26 of 100 presses are lost, after choosing an item 29 of 100. With nothing beside it: none of 100 in either (gh-51980485408).
  - In every try the menu closed, and no press reached the button when it should not. The press made half a second later always arrived.
  - So it is one fault in two places, and about one press in four on a busy machine. The check now names this task for both cases. Next: find which side drops the press; the recipe is the job's script.
- 2026-12-26T17:59Z The same trial on the thirtieth build's last tree (gh-51984066456): 18 of 100 lost after Escape, 13 of 100 after choosing an item, and the check names this task for both.
- 2026-12-26T18:05Z assigned: t1584-lost-key
- 2026-12-26T18:05Z started
- 2026-12-26T18:23Z Cause, from a trace of lost presses (gh-51987160118, x86_64, five busy programs; 6 lost tries printed, all alike):
  - The window's thread reads the press first: the input hold is asked with nothing outstanding and lets it go.
  - 0.3 ms later the popup's Escape (or Return) is handled, from the popup's own queue.
  - 0.1 ms after that the catcher, still laid over the window, takes the press and asks the menu to close. So the menu closes and the press goes with it.
  - A kept try has the other order: the key first, then the press held, then replayed after the menu is gone.
  - A control with the press sent 20 ms after the key is running.
  - The order is the renderer's: input of the window's queue is judged before input already read for a popup is handed over.
- 2026-12-26T18:29Z Renderer patch written and pushed on kit/t1617-lost-press (d5356c6bd): kit/patches/rune/proposed/popup-input-before-window-input.patch. Before a window's button or key is judged, what is already read into the popups' queue is sorted and, while a popup has one it has not handled, the window's waits.
  - The check's change (both KNOWN lines gone, a new case where the menu's item is pressed by the pointer) is a commit of its own (5c4c0a9a1) for when the pin moves.
  - Running: the case on the pin and on the patch, both processor types, 100 tries, and the menu parts on the patch with T1543's two proposed patches. Nothing verified yet.
- 2026-12-26T18:32Z The cause is known, from six lost presses that were traced. On a busy machine the app's window looks at the press before the menu has had the Escape that waits for it, so the menu, on its way out, takes the press. The repair is a small patch to the renderer; it is being tried.
