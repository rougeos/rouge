---
id: T560
title: An open menu closes when its window loses the focus
status: done
owner: resize corners agent
area: kit
created: 2026-12-22
updated: 2026-12-22T21:15Z
---

## Goal

An open menu stays open when the user presses on the desktop beside its window, under our compositor. Found on 2026-12-22 while measuring menus that leave their window (T535): the check of that press fails for today's in-window menu in both runs, and passes for the popup path.

A menu, a popover or a select that is open closes when its window stops being the focused one, whatever took the focus: a press on the desktop, on another window, on a shell piece, or a key that switches window. D63: this is what the classic guidelines do.

It is fixed in the library, for every overlay that closes on an outside press, and does not wait for the popup path.

## Done when

- [x] The cause is named: whether the window is told it lost the focus and the overlay ignores it, or the compositor does not say so on a press on the desktop
- [x] A check that fails on main today: a menu open, a press on the desktop, the menu is closed and nothing else was pressed; the same for a popover and a select, and for focus taken by another window
- [ ] Proven at 2 and 4 CPUs; kit/docs/changes.md if an author can see it; landed on a run the coordinator read

## Log

- 2026-12-22T18:11Z The failing step, from the agent that found it: our compositor headless at 1200 by 800, an app with a small window and a menu at its bottom right, on the in-window menu of today. A click on the menu's trigger opens it; a click at 10, 10, on the desktop where no window is; three seconds later the menu is still in the tree.
  - The check is in the overlay surfaces' test script on the branch kit/t535-overlay-surfaces (the step named os.window.desktop).
  - Not known: whether the window lost the keyboard focus on that press. The in-window menu closes on a press outside its own box and on its window losing the focus; on our compositor a press on the desktop may change no focus at all.
- 2026-12-22T18:11Z assigned: resize corners agent
- 2026-12-22T18:11Z started
- 2026-12-22T18:14Z The cause, from reading main (desktop/compositor at 87fd23a1, Rune at its pin 0642cfaf). It is two gaps, one on each side.
  - Compositor: a press where no window and no layer that takes the keyboard is (state.rs, button_input) changes no focus. surface_under is None, window_hit is Nothing, so nothing calls focus_window or clears the keyboard. The window keeps the keyboard and stays activated, so its app is never told.
  - Library: when the window does lose the focus (another window, a shell piece, a key that switches window), nothing dismisses an open overlay. The library's on_window_focus (backend-rune view.rs) only sets window_inactive, for the inactive: styles. Rune's modal (rune-el focus/modal.rs, which overlay.rs uses through modal_tx) is dismissed by an outside press, a wheel, a secondary press and Escape, never by focus loss. Rune's window_focus(false) closes only its own popup-menu fallback.
  - So the press on the desktop fails at the compositor, and focus taken by another window would fail in the library.
  - Proposed fix, both where the cause is:
  - the compositor: a press on nothing takes the keyboard from the windows (none focused) and deactivates them, as a press on the desktop does on the Mac;
  - the library: on window focus loss, every open overlay that a press outside dismisses (modal and outside: menus, popovers, selects) gets dismiss. A dialog (no outside dismissal) stays.
  - Told the coordinator; waiting on their word before fixing.
- 2026-12-22T18:15Z The cause, named by the agent from the code, two gaps:
  - the compositor: a press where there is no window and no piece that takes the keyboard changes no focus, so the window keeps the keyboard and stays active;
  - the library: when a window does lose the focus (another window, a key), nothing closes: the window's focus change only sets the inactive look, and the shared layer of Menu, Popover and Select closes on an outside press, a wheel, a secondary press and Escape, never on the focus leaving.
  - Ruled by the coordinator: both are fixed where they are. A press on the desktop takes the keyboard from the windows and makes them inactive, the window order unchanged; a press on a piece that never takes the keyboard (the bar) is not the desktop. An overlay with an outside dismissal closes when its window goes from focused to not focused; a dialog stays; a window that never had the focus is untouched.
- 2026-12-22T18:26Z Coordinator's word to go ahead, with conditions (focus order unchanged, bar leaves focus, dismiss only on a change from focused, dialog stays).
  - Branch kit/t560-menu-focus: 9dd1a56c the checks alone, 5529c9b7 the fix (both [skip ci]).
  - Compositor: desktop_press in state.rs; a new headless step desktop_press.
  - Library: overlay::window_left from the root's on_window_focus, only after the window had the focus.
  - Kit part focus-dismiss (shard 2): test/focus_dismiss.py and test/app/focusDismiss.tsx.
  - One remote job started (20261222-182622-013c): the checks on main's code, then on the fix, three rounds at 2 CPUs and three at 4, and main, menus, dialogs, menubar once at 2.
- 2026-12-22T18:41Z First remote job (20261222-182622-013c), read.
  - The overlay parts on the fix at 2 CPUs (main, menus, dialogs, menubar): 198 PASS, 0 FAIL, 0 UNJUDGED, 278 s.
  - Compositor unit tests 97 of 97; clippy clean.
  - Headless desktop_press on main's code: 5 FAIL (no keyboard leave, no deactivation, feed unchanged). On the fix: all pass but the feed line.
  - Found: Smithay at our pin calls focus_changed only when a focus is set, never when it is unset, so the feed kept the last window. Fixed in 78173e0d.
  - The kit check focus-dismiss was not steady: it read the tree before the app had answered. Made to wait for each node in 3591ad2d; a short job checks it (20261222-184118-1012).
- 2026-12-22T18:51Z Waiting on the remote machine's line: the short job (20261222-184118-1012) has been queued about 12 minutes, first in line behind two running kit jobs.
  - Meanwhile: docs/overlays.md states the focus-loss rule (9496672e).
- 2026-12-22T19:15Z checked: The cause is named: whether the window is told it lost the focus and the overlay ignores it, or the compositor does not say so on a press on the desktop
- 2026-12-22T19:15Z checked: A check that fails on main today: a menu open, a press on the desktop, the menu is closed and nothing else was pressed; the same for a popover and a select, and for focus taken by another window
- 2026-12-22T19:15Z Evidence job (20261222-185947-6949) on head 90f26f5b, read.
  - On main's code (the fix's sources taken back to 9dd1a56c): headless desktop_press 5 FAIL; kit focus-dismiss 8 failures (menu, popover, select and context menu stay open after a press on the desktop, the window stays active).
  - On the fix: headless desktop_press, first_click, focus_feed, focus_after_menu, popup_grabs, shell: 113 PASS, 0 FAIL, 0 UNJUDGED.
  - On the fix: focus-dismiss 10 of 10 in each of six rounds, three at 2 CPUs and three at 4 (taskset), 4 to 5 s a round.
  - Compositor unit tests 97 of 97; clippy clean; --locked on every cargo command.
  - The overlay parts (main, menus, dialogs, menubar) at 2 CPUs on 5529c9b7: 198 PASS, 0 FAIL; the library's code is unchanged since.
  - Waiting on the coordinator's word for the workflow run.
- 2026-12-22T19:16Z The agent's evidence, accepted: on main's code the new checks fail (5 headless lines, 8 in the library's part); on the fix, 113 headless lines pass, and the library's part passes 10 of 10 in six pinned rounds (three at 2 CPUs, three at 4). A second fault found on the way: at our pin the compositor's library reports a focus only when one is set, never when it is unset, so after a press on the desktop the bar's feed kept the last window's name; fixed. Word given for the workflow run, on main merged.
- 2026-12-22T19:17Z The coordinator accepted the evidence and gave its word for the workflow run, after a merge of main and one more remote check at 2 CPUs.
  - Merged origin/main (dba28cf0); the README says why desktop_press calls focus_changed (Smithay's pin), overlays.md that the switching-key case is unchecked until that key exists.
  - Remote job 20261222-191654-5c30: main, menus, dialogs, menubar and focus-dismiss at 2 CPUs on the merged head.
- 2026-12-22T19:35Z Merged head 1ddd05ab: remote check at 2 CPUs, 208 PASS, 0 FAIL, 0 UNJUDGED (main, menus, dialogs, menubar, focus-dismiss).
  - The push with [x86_64-now] started no run: the paths filter saw an empty push, since earlier pushes were [skip ci].
  - Started by hand: kit 51150791385 (x86_64 and macOS asked), desktop 51150798927.
- 2026-12-22T19:47Z The compositor's workflow run on the merged head failed one line on each painter: a maximized frame's top corners read as an inactive frame's right after a double press on its bar. Every other step passed. Read by the coordinator and sent back whole; the likely cause (a press on a frame's own bar unsetting the focus) is to be checked, and the whole headless check run before the next push.
- 2026-12-22T19:50Z Desktop run 51150798927 failed one line on each painter, server_frames: "a maximized frame is square, with no shadow" reads the inactive bar (160,168,176) after a double press on the bar.
  - Remote 20261222-194638-439f: the step fails at the head and passes with state.rs as on main, so the cause is in my change.
  - Remote 20261222-195031-38a4: traces who calls desktop_press in that step.
- 2026-12-22T19:59Z Merged origin/main again (the system keys, T555) as 0a9f504c, not pushed. Only conflict: the headless check's step list and times; kept both. desktop_press measured 2.1 s on each painter.
  - The trace job (20261222-195031-38a4) failed on the broken remote slot 2 (exit 125), not on the check. Waiting for the coordinator's word that the machine is repaired.
  - Kit run 51150791385: every arm64 job green; x86_64 in progress.
- 2026-12-22T20:10Z Cause of the server_frames failure found, by a trace of desktop_press's callers on the remote (20261222-200534-aa21): one call, at (356, 210), with the window zoomed at (0, 28) but still 340x220.
  - A bar drag 0.4 s before the double press set the double press's clock, so the double press's FIRST press zoomed; the zoom moved the window before its app drew the new size, and the second press fell on the desktop where the bar had been.
  - Fix at the cause (2e44ecee): a press on the bar that became a move is no first press of a double press. server_frames now checks the first press does not zoom and the frame stays active through the drag.
  - Merged main again (0a9f504c, the system keys). The whole headless check, both painters, runs on the remote: 20261222-201012-951b.
- 2026-12-22T20:10Z The failed compositor run's cause is found: a drag on a window's bar followed within half a second by a press was taken as a double press, so the window zoomed and the next press landed on the desktop. That fault was there before this task; this task's change made it visible (a press on the desktop now takes the focus from the window). Fixed where it is: a press that turned into a move is not the first press of a double press. The check now holds that exact case. The whole headless check is running on the remote before a new workflow run.
- 2026-12-22T20:38Z Kit run 51150791385 (merged head 1ddd05ab): success, every job, both architectures.
  - behaviour-2 arm64: focus-dismiss 10 of 10 PASS (5 s). x86_64: UNJUDGED, as every part under our compositor there (no compositor binary in x86_64 jobs).
  - settled.*: 39 lines, all PASS (behaviour-1 and -2, each architecture). FAIL 0 in every job.
  - Remote 20261222-201012-951b at 2e44ecee: the whole headless check, both painters, 2514 PASS, 0 FAIL, 0 UNJUDGED (1331 s); unit tests 109 of 109; clippy clean.
  - Waiting on the coordinator's word for the new desktop run.
- 2026-12-22T20:38Z The framework's run (51150791385 on 1ddd05ab) is green on both architectures as the agent counts it: the 10 focus-dismiss lines pass on arm64, and the 39 settled lines on both. The whole headless check of the compositor on the remote machine at 2e44ecee: 2,514 PASS, 0 FAIL on both painters, 109 unit tests, clippy clean, with the new lines for the double-press fix.
  - Not landed yet: the remote job's output holds 30 Python tracebacks with no failing line beside them, which the coordinator wants explained (a check that died uncounted, or something already on main); and the desktop workflow's run on the merged head is started now.
- 2026-12-22T20:39Z Merged origin/main (e2cba30f: the renderer pin, the memory fix). Desktop run started by hand on the coordinator's word: 51164162441.
  - The coordinator asks that the 30 tracebacks in the remote headless output be explained before landing: remote job 20261222-203925-1064 places each in its step and painter, at the head and at main's compositor.
- 2026-12-22T20:49Z Both runs read by the coordinator. Desktop run 51164162441 on the merged head e2cba30f: every part green, 2,543 PASS, 0 FAIL, one frame-time line unjudged for a loaded machine, 109 unit tests, no traceback in any part; the desktop-press lines and the double-press-after-drag lines pass on both painters. Framework run 51150791385 on 1ddd05ab: the 10 focus-dismissal lines pass under our compositor on arm64, the 39 settled lines on both architectures, no failure.
  - The landing waits only on where the remote job's 30 tracebacks come from.
- 2026-12-22T21:10Z done
- 2026-12-22T21:15Z Desktop run 51164162441 on e2cba30f: success, every job; 0 FAIL; one UNJUDGED (gles frame time on a loaded runner); every T560 line PASS on both painters.
  - The tracebacks are explained: Python's 'Exception ignored while finalizing file' BrokenPipeError, at the teardown of a step's test clients; no check dies, each step's printed count matches its lines.
  - At the head (20261222-203925-1064): 54, in stuck (23), first_place (1) and cursor_pictures (3) on each painter.
  - At main's compositor fec64e1f (20261222-210833-f456): the same 54 in the same steps. Not this branch's; a task of its own.
  - Slot folders of this task removed (build/t560-tb); the slot's sources restored to the head.

## Result

On main as 890d1fbd.
A press on the desktop or on the bar ends an app's open menu, popover, select or context menu, and a window that loses the keyboard closes them; a dialog stays.
Read by the coordinator: desktop run 51164162441 (every part green, the task's lines passing on both painters, 109 unit tests) and framework run 51150791385 (the ten focus lines passing on arm64).
The tracebacks seen on the remote machine are a test client's pipe closed at teardown, in three steps the branch does not touch; no check dies and the hosted runs print none.
