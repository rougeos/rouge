---
id: T949
title: Windows — Report when a chooser first appears and how it gains focus
status: queued
owner: t625-default-apps
area: kit
created: 2026-12-23
updated: 2026-12-23T22:58Z
parent: T664
---

## Goal

T935 requires Files to tell the desktop when a particular dialog is on screen. Files also needs to ignore confirmation for 500 ms after that frame or when focus returns without a press on the dialog.

Two dialogs may live beside a Files browser. The browser can paint first. A callback on the next commit of the shared renderer cannot tell us which window is visible. Show Apps the supported per-window signals, including how to reject held keys and clicks carried over from the caller.

## Done when

- [ ] Confirm the public signal for first presentation of a specific window, focus with or without a pointer press and a key already held. Identify any missing operation with Apps.
- [ ] Use two windows and a delayed dialog. No event from the other window can start its clock. Verify keyboard, pointer and accessible confirmation under T935. Tell Apps how to wire it.

## Log

- 2026-12-23T17:56Z assigned: t625-default-apps
- 2026-12-23T17:58Z T948 checked two simultaneous requests with a controlled clock. Presentation at 2500 ms refused confirmation at 2999 and accepted it at 3000. Keyboard refocus started a fresh interval.
  - A delayed default or assistive action must preserve the time the gesture began. The first press of a double, repeats and cancelled gestures matter. Escape and Cancel remain immediate. Shared the trial with Kit.
- 2026-12-23T20:46Z Agreed with the agent of T820 what its second step carries for this task: the frame that is on the screen and the window's focus name their window, as a key already does.
  - What stays here: the cause of the focus, when a gesture began, and whether a key was already held. Not started; it comes after T820's roots.
- 2026-12-23T22:49Z The shape of what T820's step 2b gives this task was read, and it fits: an event of its own when a window's first frame with content is on the screen, one for the keyboard that comes or goes, each with its window, and a key's window as today.
  - Asked of T820's agent:
  - the first counts only a frame that reached the display, and says when the display did not confirm it;
  - the second carries its time;
  - a <Window> that takes over an open window is told who has the keyboard;
  - both moments are kept on a clock that cannot be set.
  - Still not started: it comes after step 2b, on the coordinator's word.
- 2026-12-23T22:58Z The coordinator agrees with the four additions to step 2b, the first two from the start. T820's step 1 is on main (d326d0cae); this task goes on waiting for step 2.
