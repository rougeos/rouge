---
id: T949
title: Windows — Report when a chooser first appears and how it gains focus
status: in-progress
owner: t625-default-apps
area: kit
created: 2026-12-23
updated: 2026-12-24T02:03Z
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
- 2026-12-24T01:58Z started
- 2026-12-24T01:58Z Started, on the coordinator's word: the plan first, over T820's step 2b in kit/joint-g0 (b6bda7b5b). The code follows once that tree compiles.
- 2026-12-24T02:01Z The plan is with the coordinator, and Apps is asked whether an operation is missing. No code yet.
  - Two things an app writes: a window's onShown, once its first frame is on the screen; and mayConfirm(), asked by the function that confirms.
  - The backend decides, on one clock: a press counts from when the button went down, a double press from its first, a held key's repeat never confirms, and each window has its own moments.
  - One place is not exact: Wayland does not say which press gave a window the keyboard, so a press within 30 ms of it is taken as the cause. The real distance is to be measured on both compositors.
- 2026-12-24T02:02Z The coordinator agrees to the plan and to both names. The code starts from kit/joint-g0 once the coordinator says that it compiles.
  - Added by the coordinator:
  - in a development run, one log line says which window held a press back and which of the two moments it was;
  - a button's pressed look comes and goes as always;
  - an early press never moves the start of the 500 ms, so a person who presses Return again gets through.
  - The difference between the compositor's time and ours for a press is measured; more than one frame on a busy machine goes on the list for a later pin.
- 2026-12-24T02:03Z Apps: the two operations fit the Files code, nothing is missing. It would rather keep the 500 ms where the cause of the focus is unclear, and a press within 30 ms alone can be meant for the window that just closed.
  - The rule now asks for a second fact: the pointer was in the window before the keyboard came. When one dialog closes over another, the pointer enters the lower one with the keyboard, not before it, so the second press of a double is refused.
  - To be checked in a session: that very case, with the second press at 0 to 60 ms after the first dialog closes.
- 2026-12-24T02:03Z The coordinator's rule for the unclear case (written before it had read the point above): whatever is unclear keeps the 500 ms.
  - A press counts as what gave the window the keyboard only if all of this holds:
  - it is a press of the pointer on that window, within the smallest bound that is measured;
  - the window has been on the screen for 500 ms;
  - the window was reading its input without a pause just before;
  - and, from the entry above, the pointer was in the window before the keyboard came.
  - If the measurement shows no bound that is safe on a busy machine, there is no exception, and the page says so.
