---
id: T1617
title: Kit: a press right after Escape is sometimes swallowed beside a menu in its own surface
status: done
owner: t1584-lost-key
area: kit
created: 2026-12-26
updated: 2026-12-26T21:05Z
---

## Goal

A press made right after Escape closes a menu in a surface of its own is sometimes swallowed when the app is slow to answer: in 7 to 8 of 100 tries of slow-press.surface-escape.

It fails safe: nothing is pressed that should not be. Only a window's menu in a surface of its own has it, which is off by default.

Likely the popup's Escape and the window's press being read from two queues, the press judged first. Not proven: 100 traced tries (gh-51939705589, with the Wayland log on) all had the Escape first and all passed. Until then the case prints KNOWN in test/slow_press.py.

## Done when

- [x] A trace of a swallowed press shows the cause
- [x] slow-press.surface-escape passes 100 of 100 and the KNOWN is gone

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
- 2026-12-26T18:38Z Control for the cause (gh-51989285732, x86_64 with five busy programs, the pin, the same trace): the press sent 20 ms after the key instead of at once. Lost: 0 of 100 after Escape and 0 of 100 after choosing.
- 2026-12-26T18:38Z checked: A trace of a swallowed press shows the cause
- 2026-12-26T19:10Z The patch repairs it (hosted runners, five busy programs, 100 tries a case; lost after Escape / after choosing by key / after pressing the item):
  - pin: x86_64 20 / 10 / 10 (gh-51990016178), arm64 19 / 20 / 10 (gh-51990022134). The press on the item by pointer loses the next press too.
  - with the patch and T1543's two proposed patches: 0 / 0 / 0 on both, under load and with nothing beside it (gh-51990028641, gh-51990034847).
  - x86_64 with the three patches: menu, overlay, surface and slow-press parts 385 passed, 0 failed, one KNOWN of T577; slow-press under load again 26 of 26, its .kept cases included (gh-51990041262).
  - counted (gh-51990047428): with no popup ever opened the probe is never set (35 presses, 0 asks); after popups, 163 asks found none open and stopped there, 95 found one open, 8 found input waiting. Wakes themselves were not counted.
  - On main the KNOWN stays until the pin moves; 5c4c0a9a1 removes it then.
- 2026-12-26T19:12Z Read by the coordinator: with five busy programs 10 to 20 of 100 clicks are lost without the repair, on both processor types, and none of 100 with it, in each of the three cases (Escape, an item chosen by key, an item clicked). It goes in with the renderer's next pin.
- 2026-12-26T19:14Z The renderer's commit and the pin are made, on the branch kit/pin-t. Left: the menu and surface parts on arm64, then a whole run with the build after the thirty-first.
- 2026-12-26T19:15Z The kit coordinator has the fork commit and the pin on kit/pin-t (f1ab3e3ba, with T1714's small blurs, without T1543's two patches). Running there on arm64: the menu, overlay, surface and slow-press parts (gh-51995490352) and the whole conformance suite, first-frame and the input groups included (gh-51995514946).
- 2026-12-26T19:35Z Conformance on kit/pin-t, arm64 (gh-51995514946): 264 PASS, 0 FAIL, 0 UNJUDGED, one KNOWN of T098 (scroll.replay.regrab-bounce).
  - The first parts job there (gh-51995490352) had no compositor, so nine parts were UNJUDGED; they are being run again with it built (gh-51996972766).
- 2026-12-26T19:39Z Arm64 on kit/pin-t: the menu, overlay, surface and slow-press parts, 385 PASS, 0 FAIL, 0 UNJUDGED between the two jobs (gh-51995490352 for those that need no compositor, gh-51996972766 for the other nine).
- 2026-12-26T19:39Z The coordinator read the trials on the renderer's next version, arm64: the nine parts that need the compositor, 231 lines, none red, none skipped, and the two lines that were known faults are gone; the other parts 154 lines; the whole conformance suite 264. On x86_64 the parts were read before.
  - It goes in with the build after the thirty-first, as the renderer's version moves there.
- 2026-12-26T19:40Z The rule that a hosted job ends red on an unjudged part is one sentence in kit/docs/remote.md, on kit/t1617-remote-note (5c41349be), to be landed with the pin.
- 2026-12-26T21:05Z checked: slow-press.surface-escape passes 100 of 100 and the KNOWN is gone
- 2026-12-26T21:05Z done

## Result

A click right after a menu closes reaches what is under it, also when the app is busy. It is on main (29a9b5617) with the renderer's new version.
  - With five busy programs beside it, 10 to 20 of 100 clicks were lost, and none of 100 now, on both processor types: after Escape, after an item chosen by key, and after an item pressed with the pointer.
  - The two lines that were known to fail at times are ordinary checks again.
