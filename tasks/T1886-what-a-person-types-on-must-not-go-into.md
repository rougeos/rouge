---
id: T1886
title: What a person types on must not go into the next field when a form is being sent
status: done
owner: t1886-focus-stays
area: kit
created: 2026-12-27
updated: 2026-12-27T14:15Z
---

## Goal

A page disables a field while it sends what was typed. The renderer then gives the keyboard to the next element that can have it. What the person still types goes there: into the next field, to a button, or to the window as a shortcut.

Found while the password field was built (T1825), where it is repaired: a password field that is disabled keeps the keyboard and takes nothing.

The same is wanted for every element that can have the keyboard. For fields it was read in the code and not tried yet.

## Done when

- [x] Decide from the platform guidelines and from what the renderer does today where the keyboard goes when the element that has it is disabled, and write it on the page about focus.
- [x] Letters typed on after a field was disabled reach no other field, no button and no shortcut of the window. A second press of Space or Return after a button was disabled presses no other button. A check shows both, seen red.
- [x] Tab goes on from the disabled element's place, and an element that is enabled again has the keyboard as before.

## Log

- 2026-12-27T08:49Z assigned: t1886-focus-stays
- 2026-12-27T08:49Z started
- 2026-12-27T08:57Z Tried today's behavior (hosted job gh-52084322394, eight kinds of element):
  - disabling the focused element moves the keyboard to the next one that can have it
  - what is typed then goes into the next field; Space and Return press the next button, switch or segment, or open the next select
  - Return presses the dialog's default button
  - Plan sent to kit-coordinator.
- 2026-12-27T09:16Z Check kept-focus written (part in shard 5) and seen red on today's code: hosted job gh-52086279615, 41 lines FAIL.
  - The change is pushed (keeps the keyboard, takes nothing, in the framework's view only); trying it now.
- 2026-12-27T10:30Z kept-focus passes on the change (86 lines, 0 failed, arm64: hosted job gh-52093955550).
  - Faults put back and seen caught (jobs gh-52091452903, gh-52091465896):
  - typed keys not swallowed: 20 FAIL
  - ring and looks left on: 9 FAIL
  - not kept focusable: 29 FAIL
  - never let go after the keyboard left: 10 FAIL
  - others in a switched-off box not told: 1 FAIL
  - Two guards that no fault could turn red were removed.
  - Full kit run with x86_64 started on the branch.
- 2026-12-27T10:51Z Read by the coordinator at a1fe895f9: the way is right. Asked before it is taken: paste, cut and undo by their keys on a field that is switched off; the window losing the keyboard and getting it back meanwhile; an open composition; and what the look at each batch costs.
- 2026-12-27T11:48Z Coordinator's four points, on 78b51e525 (hosted, arm64).
  - Paste, cut, undo by keys: the renderer already refuses them on the kept field.
  - An edit asked by the app's menu in the same batch: now refused; fields in a switched-off box included.
  - Another app's window takes the keyboard while the app is at work: kept holds.
  - Input method's commit after the switch-off: nothing goes in.
  - The focused node is looked up once per focus move, not per batch.
  - 101 lines pass; the new ones were each seen red with a fault (gh-52101633586, gh-52100126244, gh-52102389871).
  - The full run on a1fe895f9 passed on arm64, x86_64 and macOS (run 52095153256); the final head's run is in progress.
- 2026-12-27T12:29Z Window check made to go by order, not the clock (e825920f7).
  - The part three times on each type: 101 lines, 0 failed, all six runs (gh-52105790607 arm64, gh-52105795391 x86_64).
  - Full run on 78b51e525 passed on arm64, x86_64 and macOS (run 52102392808).
- 2026-12-27T12:29Z The whole run 52102392808 is read: every job green on both processor types and macOS, no check line fewer than on main. The six repeats of the new check are green too (101 lines each). Joined into the forty-first version.
- 2026-12-27T12:29Z Handed in and accepted. Known limits:
  - Nothing checks this on macOS yet; there the same code runs, seen only by the general suite.
  - Whether text that is still being composed stays drawn in a field that is switched off was not looked at. Nothing of it goes in.
  - Function keys are swallowed too; only Escape, Tab and keys with Command or Control pass.
- 2026-12-27T14:09Z Accepted at e825920f7 and joined into the forty-first version (kit-coordinator). Nothing left to do here; waiting for the word that it is on main, then the worktree is removed.
- 2026-12-27T14:15Z checked: Decide from the platform guidelines and from what the renderer does today where the keyboard goes when the element that has it is disabled, and write it on the page about focus.
- 2026-12-27T14:15Z checked: Letters typed on after a field was disabled reach no other field, no button and no shortcut of the window. A second press of Space or Return after a button was disabled presses no other button. A check shows both, seen red.
- 2026-12-27T14:15Z checked: Tab goes on from the disabled element's place, and an element that is enabled again has the keyboard as before.
- 2026-12-27T14:15Z done

## Result

On main in the forty-first version (d1042e094): what is switched off while it has the keyboard keeps it. What a person types on goes nowhere, Tab goes on from there, and once it is switched on again it has the keyboard as before. The rule is in kit/docs/protocol.md. No check of its own on macOS yet.
