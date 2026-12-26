---
id: T683
title: Compositor: an Electron app's menu logs a popup the library does not know
status: done
owner: t451-window-align
area: kit
created: 2026-12-23
updated: 2026-12-23T14:14Z
---

## Goal

An app's own menu opens without an error in the compositor's log.

Read by the OS coordinator on the test machine on 2026-12-23, with a real Electron app (native Wayland): when its menu opened, the compositor logged once "surface missing from known popups", from the Wayland library it is built on.

The menu was drawn and closed correctly, so nothing is seen by a person today. It may hide a popup that is not tracked: not dismissed by a press outside, or left behind when its app ends.

## Done when

- [x] The cause is known: the app, the library or our own popup code
- [x] A popup in that state is dismissed by a press outside and goes with its app, with a check; or a reason why it cannot be left behind
- [x] Fixed on our side, or a row in the desktop's upstream list

## Log

- 2026-12-23T09:03Z assigned: t451-window-align
- 2026-12-23T09:03Z started
- 2026-12-23T09:06Z Cause found by reading; nothing run yet. The line is the library's, for an order of requests the protocol allows.
  - An app closes a popup by destroying its xdg_popup, then attaching no buffer to the bare surface and committing. The library's commit check stays on that surface, finds no parent (the destroy cleared it), looks for the popup to raise an error on it, finds none, and logs the line.
  - Chromium's current source does this each time it hides a popup, and once more when it shows one again on the same surface. Which version the app on the test machine has was not read.
  - The library fixed it on 2026-12-21 (ffdc374943c7, after our pin): it returns early when the surface has no live popup. Its comment names GTK 4 as doing the same, so this is not only Electron.
  - Nothing found so far that a person could notice: the popup is dead to the compositor at the destroy, so it is not drawn, not hit, and its grab ends there (T583).
  - Next: a check with a client that does exactly this, then a row in the compositor's upstream list.
- 2026-12-23T09:08Z Check and upstream row written: 59a812ba4 on kit/t683-unknown-popup, not run yet.
  - The test client can now hide a menu as Chromium and GTK 4 do, and show it again on the same surface. The check (in popup_keyboard) looks at the picture, the keyboard, the grabs, a press outside, and the app ended with such a menu open.
  - It also fails on any other error or warning in the log, and says when the library no longer writes this line, so the row can go.
  - No change to the compositor's own code: nothing was found to fix there.
  - Remote job 20261223-090754-f5d1 is waiting in the line. It also breaks the code once, to see the check fail.
- 2026-12-23T09:59Z checked: The cause is known: the app, the library or our own popup code
- 2026-12-23T09:59Z checked: A popup in that state is dismissed by a press outside and goes with its app, with a check; or a reason why it cannot be left behind
- 2026-12-23T09:59Z Remote job 20261223-090754-f5d1 on 59a812ba4 passed, and it confirms the cause.
  - The test client commits a hidden menu's bare surface 5 times in the check, and the library logged the line 5 times, with each renderer. Nothing else was logged as an error or a warning.
  - The hidden menu left nothing: no picture, no grab, the keyboard back on the window. Shown again on the same surface, it was drawn, dismissed by a press outside, and gone with its app.
  - popup_keyboard: 0 failed with pixman, with gles, and with pixman at 2 CPUs
  - popup_grabs, focus_after_menu and desktop_press: 0 failed with both renderers; clippy clean
  - seen to fail: with the grab's end at a popup's destroy taken out, the hidden menu's line fails (both grabs left set)
  - Head f8eab2018 on kit/t683-unknown-popup adds only the step's measured time (20.3 s), set to 22 s in the table; that commit was not run.
  - Not checked: the real Electron app, and the other steps of the headless check. The third item becomes true when the row lands.
- 2026-12-23T10:00Z checked: Fixed on our side, or a row in the desktop's upstream list
- 2026-12-23T10:00Z done
- 2026-12-23T13:00Z The step popup_keyboard failed once today on the event loop's warning of a source that no longer exists (run 51335509365). Read by the agent of T535, at the coordinator's word (#5951); not proven by a run yet.
  - The source is a timer of ours, the one that sends frame callbacks one frame after a pass that drew nothing. A frame drawn meanwhile removed it.
  - That frame has a timer of its own, due a moment earlier. When both are due as the loop wakes, the first removes the second, whose event the loop already holds.
  - Nothing is lost: the drawn frame sends the callbacks itself.
  - It is not rare. The line is in 20 places of the hosted logs kept so far, with both renderers; only this step fails on it.
  - Fix on kit/t683-removed-source (ea410c610, [skip ci]): the timer is no longer removed, and ends by itself with nothing to do. The check is unchanged and still fails on any such line.
  - Remote job 20261223-130047-f199 is queued: main with each removal told in the log, then the fix.
- 2026-12-23T13:02Z The other sources of ours whose removal could give the same warning. Read, not seen in a log; left as they are at the coordinator's word (#5987). I had told of three; there are six. In each, the event was waiting in the loop when another event of the same turn removed its source.
  - A held system key's repeat (state.rs, key_repeat_stop): the key's release and the next repeat arrive together. The likeliest while a level is held and frames are slow to draw.
  - A shell piece's error output (shell.rs): the piece ends, and its process's end is handled before the end of its output. What it last wrote is read before the removal.
  - The session's start limit (shell.rs, send_ready): the last piece is ready just as the limit passes.
  - The display's flip watchdog (udev.rs): a page flip completes just as its 1 s passes.
  - A piece's feed (feed.rs, feed_detach): the piece goes while its connection has become writable.
  - A sandbox's socket (sandbox.rs): the sandbox's end closes while a new connection waits. That connection is not accepted, which is right, since its sandbox is gone.
  - Also counted: of 23 kept runs that have these steps' logs, 16 have the warning and 7 have none. So one clean run of the fix could still be luck.
- 2026-12-23T13:12Z Desktop run 51338617004 on ea410c610 (the fix) passed whole: all four parts of the compositor's check and the touchpad's, 2902 PASS, no FAIL and no UNJUDGED.
  - The event loop's warning is in its logs 0 times. The frame-callback checks pass with both renderers.
  - One clean run is not proof: 7 of the 23 kept runs had none before the fix. Remote job 20261223-130047-f199 decides, and is still in the line.
- 2026-12-23T14:14Z Remote job 20261223-130047-f199 has ended, passed. Counted with and without the fix, pixman and GL:
  - main (372613047), the removals written to the log: 16 warnings in 68 compositor starts. The 12 of steps run and protocol were matched by number: each names the callbacks timer removed just before, none another source.
  - With the fix (ea410c610): 0 warnings in the same 68 starts, and 0 in 34 more (stuck, faults, lesser, stage1, shell, popup_grabs, cursor_pictures). No step failed. clippy passes.
  - The job's files on the build machine are removed.

## Result

The log line at each hidden menu of an Electron app is a mistake in the Wayland library at our pin, not a fault of ours. Nothing is left behind: no picture, no hold on the keyboard or the pointer.

A check holds that, on both renderers. The library fixed it on 2026-12-21; the line goes when our pin moves (the row is in the desktop's upstream list).
