---
id: T357
title: Compositor: a popup grab right after a press on a new window is sometimes dismissed at once on GLES
status: done
owner: t253-shell-pieces
area: kit
created: 2026-12-21
updated: 2026-12-21T23:09Z
---

## Goal

A check of our compositor fails about one run in thirty on the GPU renderer, and the cause may be in the compositor.

The stuck step's S1 on GLES, 'a client holding a popup grab that stops answering: its popup dismissed', failed three times in the desktop workflow's 88 runs since 2026-12-19 (50765731606's first attempt, 50773801342, 50800272469), with 'ok done 1': the popup is dismissed within 300 ms of opening, before the client is made unresponsive.

The check does a roundtrip before taking the click's serial, so it is not a count read too early (T355 fixed those). The compositor agent's guess, not verified: the compositor refuses the grab after a click on a window that has only just opened, under GLES.

## Done when

- [ ] The cause, with evidence: the compositor's log and the protocol's messages around a failing start, reproduced or read from the three failed runs
- [ ] If the compositor refuses a grab it should grant (a press on a window just opened): the fix, with a check that fails without it on both renderers
- [ ] If it is the check: the check fixed the way T355's were

## Log

- 2026-12-21T16:00Z started
- 2026-12-21T16:03Z Branch kit/t357-popup-grab from origin/main db4fd941.
  - The three failed runs' saved check logs are the check's output only; the compositor's own log is not kept, so they show no refusal line. In all three, S1 is the first check of the stuck step's 'review' compositor, a fresh one: the first window, a click, then the popup with the click's serial.
  - Commit d7852809 (pushed with [skip ci]) adds:
  - a debug line per popup grab, granted or refused, with what it was judged on (target rouge_compositor::popup_grab): the serial and whose input it was, the keyboard's and the pointer's focus and grabs, the client's answering, and the window's state;
  - info lines for the two refusals that were silent (the popup manager's, and a stuck client's new popup), and debug lines for the other dismissals;
  - in the check, S1 prints the compositor's lines from the moment of its popup when it fails.
  - Reproducing on the remote machine: run 20261221-160326-43db, the stuck step on GLES 40 times, 4 at a time.
- 2026-12-21T16:29Z Reproducing, so far:
  - The remote machine (18 cores, Fedora's Mesa): the stuck step on GLES 160 times (40 four at a time, then 120 ten at a time): S1 passed every time, 0 failures of any check.
  - One guess tested and ruled out: a pong read after the ping's timer when the compositor itself is held past the delay (a slow GLES frame). A check holds the loop 1 s with a new test-only request, test_stall; it passes on main on both renderers, because calloop dispatches the ready descriptors before the expired timers. The check stays (commit 4994467e) as a guard.
  - Now on the workflow's own runner, where all three failures were: a temporary commit (f9f3cec1, reverted next) runs the stuck step on GLES 20 times with the popup grab's debug lines; run 50846416743.
- 2026-12-21T16:34Z The cause, found by reading calloop's loop and then shown by a check:
  - A press pings its client. The ping is queued at the press, and its 600 ms timer starts then.
  - It is sent to the client only at the end of that turn of the loop, after the idle callbacks, and the frame the press asked for is drawn in one of them.
  - So a slow frame after a press (a fresh compositor's first frames on llvmpipe, on a 4-core runner) eats the client's time. The ping reaches it late, the timer expires before its pong can come, and the client is marked not answering for a moment.
  - A popup made in that moment is dismissed at once ('ok done 1'). The second dismissal of the same popup, when the check really makes the client stop answering, gives 'done 1 -> 2'. All three CI failures show exactly that.
  - The check, written first: test_click takes slow_frame_ms (test input only), an idle callback that holds the loop after the click, before the flush. With 1000 ms on main: a 'did not answer a ping' line for a client that answered at once, on pixman and GLES (FAIL both).
  - The fix: the ping is flushed as it is sent (state.rs, ping_window). After it, both pass. The grab rule is not touched.
- 2026-12-21T16:49Z The temporary repeat on the workflow's runner (run 50846416743): the stuck step on GLES 20 times, S1 passed all 20; at about 3 in 88 runs, 20 tries catch it less often than not. So the evidence is the mechanism and the check that shows it on main on both renderers, not a caught CI failure.
  - The check and the fix are committed on kit/t357-popup-grab (2fae442f the check with the temporary repeat reverted, 7a90ffab the fix), not pushed yet: T351 came back first, by the coordinator's order. They will be pushed after T351's fix.
- 2026-12-21T17:08Z Cause found by the compositor agent, fixed locally, not pushed yet: a press's ping was sent only at the end of the loop's turn, after the frame drawn for the press; a slow first frame on GLES used up the client's 600 ms, the client was marked as not answering for a moment, and a menu opened then was dismissed. The check (a click with a slow frame) fails on main on both renderers and passes with a flush at the ping. The rule for granting a grab is unchanged.
- 2026-12-21T22:38Z Resumed. The check made deterministic before landing: the loop is held in the click's own turn (an idle after the frame's let one renderer flush first and hid the fault on GLES now and then), and the probe answers pings 100 ms late (pong-delay), well inside the delay, so the verdict does not hang on whether its pong beats the compositor's next turn. Without the fix: FAIL 3 of 3 on each renderer; with it: PASS 3 of 3 on each.
  - Fresh branch kit/t357-ping-flush from main, without the TEMPORARY commit: 5c50055f the checks (with the debug lines and test_stall), da64c4af the fix (the ping flushed as it is sent). Clippy clean. Desktop run 50916284119 started; local full suites running.
- 2026-12-21T23:08Z Ready for the coordinator's reading: kit/t357-ping-flush, head f32f3d7f (main merged in after T351 landed; it merged cleanly).
  - Desktop run 50916432540 green. The kit run that the merge started was cancelled: this branch changes no kit file.
  - Local, at the merged head: full headless suite pixman and gles 0 failed; 26 unit tests; clippy clean.
  - The check, 5c50055f: FAIL 3 of 3 on each renderer without the fix; with the fix (da64c4af) PASS 3 of 3 on each.
  - What a client sees now: the ping goes out with the press, not after the frame the press caused. A client that answers is judged on its own time.
  - A client that really does not answer is still marked after the same 600 ms: stage1's not-answering checks and the stuck step pass unchanged.
  - The grab rule is not touched.
- 2026-12-21T23:09Z done

## Result

Landed on main as 7f96703e (branch f32f3d7f, desktop run 50916432540 green; read by the coordinator: the grab rule is untouched, the stall request sits behind the same test-only guard as the test click).
The cause, by mechanism: a press's ping was only sent at the end of the loop's turn, after the frame the press caused; a slow first frame on GLES used up the client's 600 ms, the client was marked not answering for a moment, and a menu opened then was dismissed. The ping is now sent as it is made; a client that truly does not answer is still marked after the same 600 ms.
The check holds the loop 1 s after the press and fails 3 of 3 on each renderer without the fix, passes 3 of 3 with it.
Not caught in the act: the three CI failures kept no compositor log, and 180 later tries on GLES did not reproduce it. New debug lines say what a popup grab was judged on if it ever fails again.
