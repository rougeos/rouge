---
id: T949
title: Windows — Report when a chooser first appears and how it gains focus
status: done
owner: t625-default-apps
area: kit
created: 2026-12-23
updated: 2026-12-24T07:44Z
parent: T664
---

## Goal

T935 requires Files to tell the desktop when a particular dialog is on screen. Files also needs to ignore confirmation for 500 ms after that frame or when focus returns without a press on the dialog.

Two dialogs may live beside a Files browser. The browser can paint first. A callback on the next commit of the shared renderer cannot tell us which window is visible. Show Apps the supported per-window signals, including how to reject held keys and clicks carried over from the caller.

## Done when

- [x] Confirm the public signal for first presentation of a specific window, focus with or without a pointer press and a key already held. Identify any missing operation with Apps.
- [x] Use two windows and a delayed dialog. No event from the other window can start its clock. Verify keyboard, pointer and accessible confirmation under T935. Tell Apps how to wire it.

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
- 2026-12-24T02:46Z How the two moments are held to an input: in the backend, on the clock the renderer times input by.
  - A press counts from the button going down. The renderer's observer of presses (`on_any_press`) notes each at the window's root, in a dialog and in a menu's own surface; it consumes nothing. The hook for all window events is not used: it turns off the joining of pointer moves.
  - A key counts from its going down (Space and Return both press then), assistive technology's press from its arrival.
  - Our compositor sends a first click to the app before it gives the window the keyboard. Such a press is proven to be made in a window that was seen without it, so it needs no bound in milliseconds. On another desktop the keyboard comes first and nothing proves the press: the 500 ms hold there, with no exception by time.
  - A double press counts from its first press; the one after it from the one before. So quick presses in a row get through once the time is over.
- 2026-12-24T02:54Z Written and pushed on kit/t949-confirm-guard (9be1c1b63), not compiled yet: a hosted job (gh-51495655319) compiles it, runs its tests and its new part `may-confirm` on sway and on our compositor.
  - An app writes `if (!mayConfirm()) return;` first in what confirms, and `<Window onShown>` to hear that its window is on the screen.
  - A press in a window without the keyboard counts as meant only if the pointer has been in that window for half a second. Without that, the second press of a double press that closes one dialog lands on the one under it and confirms there.
  - The types are clean, and the package's 173 tests pass on the Mac.
- 2026-12-24T03:10Z The first job (gh-51495655319, 9be1c1b63, arm64) compiled it: clippy clean, the backend's 64 tests pass, and those of the core.
  - Return pressed every 60 ms from the question's first frame is refused nine times, and confirms at 545 ms on sway and at 552 ms on our compositor.
  - A press made early and let go late, a held Return, the keyboard given back, assistive technology and a first click behave as agreed on both.
  - The check had two mistakes of its own (a menu row's name, a wait with nothing to wait for), so the menu and the double press over two windows are not judged yet. Repaired in b7f21d86e.
  - A key is read 0.4 ms after it was sent at rest, and 7 ms at the latest of 60 on a busy machine: under one frame. So the compositor's time for buttons and keys needs no pin for this now.
  - Not explained yet: `several.sway.come-and-go` failed once, with 87 KB left by a window that comes and goes (25 is the limit). A second job (gh-51497896571) compares this head with the one it was cut from, and puts five faults in, one at a time.
- 2026-12-24T03:14Z The memory that `several.sway.come-and-go` found is on the joint tree without this change too (the coordinator, 88 and 118 KB a window): not this task's.
- 2026-12-24T03:36Z The second job (gh-51497896571, b7f21d86e): a menu's choice and the double press over two windows behave as agreed on our compositor.
  - The second press of the double press landed on the window below from 10 to 150 ms after the first, and confirmed nothing there.
  - Four of the five faults put in on purpose turned the check red where they should: never asked, counted as the button is let go, a first click not held to the pointer, the keyboard's coming not counted.
  - The fifth, a held key's repeats let through, could not be judged: a held Return in a field is one submit already. The check now holds a key that the app listens for.
  - On sway no second press reached the window below. The check now moves the pointer by a point first, as a hand does.
  - A third job (gh-51501834551, 756ee211a) runs these, and the parts that the change touches.
- 2026-12-24T04:14Z The third job (gh-51501834551, 756ee211a): the new check passes three times on sway and on our compositor, and so do the 25 parts the change touches (669 checks, 0 failed). A held key's repeats let through now turn it red.
  - One fault was not caught this time: a first click not held to the pointer. So I looked for why.
  - A press and the keyboard that our compositor gives after it can be read in one go. The keyboard was then handled first, and the click was held to its half second.
  - For a person that meant: a first click on an inactive window could be refused though the pointer had rested there. It never confirmed what it should not.
  - Repaired in c57de5d46: what counts is which of the two came first. A fourth job (gh-51507358598) runs it four times, and three times with the fault.
- 2026-12-24T04:36Z Correction of the last entry. The repair in c57de5d46 did not do what I wrote: in the fourth job (gh-51507358598) the check failed in all of its four runs. It is taken back in 3bf912991.
  - What happens, from the code and the runs: our own input hold keeps a press until the app has answered the input before it, here the pointer's move. A click that is let go at once has the keyboard by the time it is handled, and nothing then proves that it came without it.
  - So such a click stays held to the keyboard's half second, by the agreed rule: what is unclear keeps it. It costs the person a second press, and never confirms by itself. A click as long as a hand's is not touched by it.
  - The check pressed and let go within a millisecond. It presses for 80 ms now. A fifth job (gh-51510429254) runs it four times, and three times with the fault.
  - The parts that passed in the third job were 23, not 25.
- 2026-12-24T04:54Z checked: Confirm the public signal for first presentation of a specific window, focus with or without a pointer press and a key already held. Identify any missing operation with Apps.
- 2026-12-24T04:54Z checked: Use two windows and a delayed dialog. No event from the other window can start its clock. Verify keyboard, pointer and accessible confirmation under T935. Tell Apps how to wire it.
- 2026-12-24T04:54Z Ready to be read: kit/t949-confirm-guard at 646e5bff3.
  - The fifth job (gh-51510429254, 3bf912991): the check passes four times of four, and fails three times of three with a first click not held to the pointer.
  - Apps has been told how to wire it.
  - Not checked: macOS (its two checks are written and have never run), x86_64 and the whole suite. They need a full run, which is the coordinator's to start.
- 2026-12-24T04:55Z Read whole by the coordinator at 646e5bff3 and accepted; merged into the next tree, whose run gives macOS, x86_64 and the whole suite their first look at it.
  - Agreed: no exception by a time bound (a first click is held to the pointer's half second instead), the quick click that is refused once, and the verdict made in the backend and carried on the event as early.
  - Left open on purpose: a Dialog that opens inside a window in use is not covered. That is a question of its own, asked again when an app needs it.
- 2026-12-24T06:49Z The macOS check of a press that comes too early is repaired: 497d51221 on kit/t949-mac-check, cut from the eighth tree. Its trial on macOS runs now (kit/t949-mac-trial), three times as it is and once with the rule taken out.
  - In the tree's first run (51525934625) the check ended with a traceback: it looked for the question by the size 480 by 320, and a window that gives no minimum is at least 400 points high. That is read from the code; the trial shows whether it is the whole cause.
  - Whether a key was early is now judged by when it began, as the rule does, and not by when the app came to it.
  - A line that cannot run is now a FAIL or an UNJUDGED of its own, and the lines after it still run.
- 2026-12-24T07:06Z The macOS half has its first judged runs, and passes: 497d51221 on kit/t949-mac-check, run 51530000443 (macOS 15, arm64).
  - Three times of three, all of the check's lines pass, the key that came early and the first click on a window behind among them. The early key began 65 to 92 ms after the window was there.
  - With the half second taken out of the rule, both of those lines fail.
  - The wrong size was the whole cause of the traceback.
  - A Linux run of the same question window follows, as its size in the test app is now the one it has.
- 2026-12-24T07:06Z The check on macOS repaired and in the next tree (7ecf14c7d). It looked for the question by a size that the window never had. Read in the trial 51530000443: three rounds of all eight lines pass, and with the half second taken out of the framework the two lines on it fail and the last one still runs.
- 2026-12-24T07:11Z The Linux run of the changed test app is green too: may-confirm 21 of 21, twice (gh-51532716307, arm64). The repair is in the next tree (7ecf14c7d). Not tried: macOS 27.
- 2026-12-24T07:44Z done

## Result

On main in 390e3c941 and 93cf98fbf: a dialog confirms nothing by a press that was meant for something else; kit run 51534947132 and desktop run 51534951840, read job by job, macOS among them.
