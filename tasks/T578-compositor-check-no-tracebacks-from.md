---
id: T578
title: Compositor check: no tracebacks from clients' pipes at clean-up
status: done
owner: menu focus agent
area: kit
created: 2026-12-22
updated: 2026-12-22T23:25Z
---

## Goal

The compositor's headless check prints dozens of Python tracebacks on the remote machine, while every check passes.

They are "Exception ignored while finalizing file" with a broken pipe: a test client's input pipe is flushed at clean-up after that client has exited. Counted on main: 54 in one run, in three steps (the not-answering window, first placement, cursor pictures), the same on both painters.

No check dies and nothing is left uncounted, but a log with 54 tracebacks hides a real one, and it held a landing for an hour (T560).

## Done when

- [x] The check closes its clients' pipes before the clients end, in the one place that tears a set of clients down
- [x] A whole run of the headless check on the remote machine prints no traceback, with the same PASS count as before
- [x] The check fails if its own output holds a traceback, so a real one cannot pass unseen

## Log

- 2026-12-22T21:15Z started
- 2026-12-22T21:17Z Branch kit/t578-check-pipes from main; 367bfbf7 ([skip ci]).
  - The cause: Probe.close wrote its quit to a client that could already have gone; the line left in the input pipe's buffer was flushed again when Python finalized the file. Probe is the only test client with an input pipe.
  - Probe.close now closes both pipes before the client ends, whatever their state.
  - watch_unseen(): a traceback from a finalizer or a thread is printed whole and counted as a failure of the running step; the step runner finalizes a step's leftovers (gc.collect) before counting it.
  - One remote job (20261222-211707-692f): the guard on made tracebacks, then the whole check at the branch and with main's check on the same build.
- 2026-12-22T21:17Z checked: The check closes its clients' pipes before the clients end, in the one place that tears a set of clients down
- 2026-12-22T21:27Z First run (20261222-211707-692f), branch at 367bfbf7: the guard on made tracebacks works (a finalizer's broken pipe and a thread's error each a counted FAIL; Probe.close on a gone client adds none).
  - But the whole check stopped after 647 PASS with an uncaught ValueError: a client closed by its step and again by its run's clean-up wrote to a closed pipe. The old close's catch-all had hidden that.
  - Fixed in 9a3f6be2: a second close only waits. The job goes on to main's check for its count; then one more run at the branch.
- 2026-12-22T21:27Z Correction: the double-close fix is b7cb566c, not 9a3f6be2.
- 2026-12-22T21:48Z Main's check on the same build (the branch does not touch the compositor): 2494 PASS, 0 FAIL, 0 UNJUDGED, 54 tracebacks; the count to match.
  - The branch at b7cb566c runs alone now: 20261222-214839-c574 (the one before it, 20261222-214824-4dd4, stopped while queued, to print a traceback's context).
- 2026-12-22T22:15Z Branch run at b7cb566c (20261222-214839-c574): 0 tracebacks; 2512 PASS; one FAIL, a timing check: 'gles at 1: the corners cost at most 1.2 ms a frame drawn in full: median on 2.32 ms, off 0.92 ms (T431)'.
  - The earlier 'main' count (2494) was the slot's stale origin/main fec64e1f, before T560's 20 lines; 2494 + 20 = 2514.
  - To settle the count and the timing line: one job with current main's check and the branch's on one build, per-step counts side by side, the machine's load recorded (20261222-221544-3595).
- 2026-12-22T22:19Z Job 20261222-221544-3595 stopped while queued: it held a git fetch, which no job may run (the slots share one object store).
  - Merged origin/main a2bb079e on the Mac (2f28c813, pushed [skip ci]); the new job (20261222-221931-b645) reads main's check with git show from the pushed history into build/t578 and removes it at its end.
- 2026-12-22T22:20Z The agent's comparison job was to fetch main inside the remote job, which the remote machine's rule forbids; the coordinator asked, the agent stopped it while it was still queued, so it never ran. Main is merged on the Mac instead and main's check file is read out of the pushed history.
- 2026-12-22T23:12Z checked: The check fails if its own output holds a traceback, so a real one cannot pass unseen
- 2026-12-22T23:12Z Side by side on one build (20261222-221931-b645; branch 2f28c813, main a2bb079e, the compositor's sources identical):
  - main's check: 2513 PASS, 0 FAIL, 0 UNJUDGED, 54 tracebacks.
  - the branch's: 2512 PASS, 0 FAIL, 1 UNJUDGED, 0 tracebacks, exit 0.
  - The one step that differs: gles corners_review, a timing line (6000 subsurfaces over a corner) not judged because the machine was loaded. The branch's run before had its one timing FAIL in the same step (the corners' cost). Main's two runs passed both. No mechanism found: the change is in the check's clean-up and between steps, not inside a step's timing; left for the workflow's runners to judge.
  - The slot keeps nothing of this task (build/t578 removed, the check file restored).
- 2026-12-22T23:12Z Correction to the last entry: the two timing lines are in different steps (the FAIL in desktop_corners, the UNJUDGED in corners_review). corners_review does use Probe, opened before its timing and closed only at the step's end, after it. The UNJUDGED is the check's own load verdict.
- 2026-12-22T23:13Z On the coordinator's word: the interleaved corners_review job was dropped while queued (it never ran), and the desktop run started by dispatch at 2f28c813: 51194994800. The coordinator reads its four parts (no traceback, no FAIL, the two timing lines).
- 2026-12-22T23:25Z checked: A whole run of the headless check on the remote machine prints no traceback, with the same PASS count as before
- 2026-12-22T23:25Z done

## Result

Landed on main as 881af3120.
The compositor's check closes a test client's pipes before the client ends, and a traceback that Python prints without raising (from a finalizer or a thread) is printed whole and fails the step it came in.
Read by the coordinator: the diff (two files), and the hosted compositor run 51194994800 on the branch: parts 1 to 4 with 711, 706, 451 and 645 passes, the touchpad 30, no FAIL, no traceback, the same counts as main's last run; the one line not judged is the frame-time line that main's run also left to a loaded runner.
On the build machine the same build gave 54 tracebacks with main's check and none with this one.
