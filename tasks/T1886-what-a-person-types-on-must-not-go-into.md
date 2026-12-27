---
id: T1886
title: What a person types on must not go into the next field when a form is being sent
status: in-progress
owner: t1886-focus-stays
area: kit
created: 2026-12-27
updated: 2026-12-27T10:30Z
---

## Goal

A page disables a field while it sends what was typed. The renderer then gives the keyboard to the next element that can have it. What the person still types goes there: into the next field, to a button, or to the window as a shortcut.

Found while the password field was built (T1825), where it is repaired: a password field that is disabled keeps the keyboard and takes nothing.

The same is wanted for every element that can have the keyboard. For fields it was read in the code and not tried yet.

## Done when

- [ ] Decide from the platform guidelines and from what the renderer does today where the keyboard goes when the element that has it is disabled, and write it on the page about focus.
- [ ] Letters typed on after a field was disabled reach no other field, no button and no shortcut of the window. A second press of Space or Return after a button was disabled presses no other button. A check shows both, seen red.
- [ ] Tab goes on from the disabled element's place, and an element that is enabled again has the keyboard as before.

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
