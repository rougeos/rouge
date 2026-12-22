---
id: T569
title: Framework: a kept app closed before its first content does not reopen
status: done
owner: app-launch agent
area: kit
created: 2026-12-22
updated: 2026-12-22T21:54Z
---

## Goal

A kept app whose first window is closed before its content has appeared does not open a window when it is started again.

Found by the apps side on Files (their T562), 2026-12-22, five times of five under our compositor run headless: Files is started by its desktop entry, its first surface is closed before any content is drawn, and 350 ms later the same entry is started again. The process is still there and still owns its bus name, a window key is left in its database, and no window appears. Closing after the content has appeared works.

Their guess, not confirmed: the window's close reaches the reconciler before the window has been claimed.

## Done when

- [x] The cause is named from a trace, not from the guess
- [x] A check in the lifetime part closes the first surface before the first content and starts the app again: a window appears; it fails on main as it is today
- [x] The fix, with the kept window state consistent after such a close

## Log

- 2026-12-22T19:09Z Given to the app-launch agent, ahead of T558's code: the cause from a trace, the failing check, then the fix.
- 2026-12-22T19:14Z started
- 2026-12-22T19:14Z Read the apps side's probe (their worktree, read only): early.py, early.log, early-close.log.
  - The probe closes the window 1 ms after it maps, before any content; 350 ms later it starts the same desktop entry again, which hands the running process an activate.
  - Five times in five: the same process keeps the name, a key stays in the database, and no window appears.
  - Reading kit, the likely path, still to be shown by a trace: the backend sends windowclosed only to a connected app thread (lib.rs, emit, drops an event when no thread has connected); the app thread connects in render().
  - A close before that is lost: the app's first <Window> then counts as open, and an activate does nothing.
  - Branch kit/t569-early-close from main; the check in the lifetime part, with a trace of the window's state, first.
- 2026-12-22T19:24Z Cause named from a trace: remote run 20261222-191621-dcd8, at 92c3c062 (main, the check and a trace of the window's state, KIT_TRACE_WINDOW; no fix).
  - The check fails on main, in all 8 lines of two rounds on sway and ours: onClose 0 times, the <Window> still counted rendered, no window after a second start that handed an activate.
  - Trace, ours: the backend sees the close with connected=false; the app's thread connects 1516 ms later; the app claims its <Window> with windowShown true and never gets windowclosed.
  - Cause: the backend sends windowclosed only to a connected app thread (lib.rs, emit), and the thread connects in its first render().
  - Files renders after its first folder is ready, so a close before then is dropped, and its first <Window> counts as open with no window.
  - Fix written, not pushed (4cd8c44f), told to the kit coordinator first.
- 2026-12-22T19:24Z checked: The cause is named from a trace, not from the guess
- 2026-12-22T19:24Z checked: A check in the lifetime part closes the first surface before the first content and starts the app again: a window appears; it fails on main as it is today
- 2026-12-22T19:25Z checked: The cause is named from a trace, not from the guess
- 2026-12-22T19:25Z The cause, from a trace on main with the new check failing in all 8 lines: the backend sends a window's close to the app only once the app's thread has connected, which happens at its first render; a close made before that is dropped. Files renders only after its first folder is ready, so a close in that time is lost: the app's first window then counts as open, a later activate changes nothing, and the window's key is never retired.
  - The fix, accepted in design: the backend holds the close with the launches waiting for the connection, in order; the first window the app mounts is told of it; a show request still waiting from before the close is dropped.
  - Asked in the check: a second start both before and after the app's first render, a close with no second start, an app that is not kept, and the same by the bus.
- 2026-12-22T19:31Z Fix pushed on the kit coordinator's word (#2887), with the cases it asked for in the check (e66a0918):
  - by the launcher and by the bus; a second launch held (before the first render) and after; a close with no second launch (the window key gone); an app that is not kept (it ends, 0, no key).
  - The fix, in three parts:
  - backend: windowclosed and closing are held, in order with the launches, until the app's thread connects; a closing waits for that at most 2 s (CONNECT_BOUND), then its own 200 ms;
  - reconciler: a close with no <Window> claimed goes to the first one mounted (its onClose, once);
  - a waiting show launch from before a close is dropped at that close.
  - Remote run 20261222-193131-3d7f: the lifetime part twice, launches and closing, and the lifetime part on main's sources for the lines beside.
- 2026-12-22T19:40Z Remote run 20261222-193131-3d7f passed at e66a0918.
  - At the fix, two rounds: lifetime 37 PASS, 0 FAIL each; launches and closing 39 PASS, 0 FAIL; type check OK; react unit tests 12 of 12.
  - On main's sources with the same checks: all 16 new lines fail (8 on each compositor), the other 21 pass.
  - Follow-up 7b3bd823, not yet run: the close waits for the app's window key first, so that a key left on main shows; one trace field renamed.
  - Head and lines sent to the kit coordinator.
- 2026-12-22T19:40Z checked: The fix, with the kept window state consistent after such a close
- 2026-12-22T19:41Z The fix passed its remote job with every case the coordinator asked for: eight new lines on each compositor that fail on main and pass at the fix, among them a close and a second start both before the first render (one window, shown at the render) and an app that is not kept, which is now told of its close. The word for the workflow run is given.
- 2026-12-22T19:42Z Workflow run 51152090826 started at b357b800 (main merged, ecc6c8b1; the lifetime part's 39 s in kit/docs/ci.md). The head was sent to the apps coordinator, for early.py to be tried before the landing.
- 2026-12-22T19:44Z The apps coordinator's review found two things in the fix, both accepted by the coordinator: a launch that is only an action cleared a close no window had claimed, and a second start before the first render let a close go untold. Ruled: an action that shows nothing leaves the close standing; every close is told once, with no exception. Both get cases by both routes; the run in flight no longer decides the landing.
- 2026-12-22T19:48Z The two points of the apps coordinator's review (#2925), as the kit coordinator settled them (#2926):
  - an action held with an early close no longer clears it; an activate held after the close no longer skips its onClose.
  - Change 2bff8452 (pushed [skip ci], so the run in flight is not cancelled):
  - launches after an early close are held until the first <Window> has been told (onClose, once) and that render committed, then reach onLaunch in order;
  - the window is never asked for in between, so nothing flashes: it is mapped once, when a launch shows it.
  - Checks: held-start and held-bus now assert onClose exactly once and before every launch; new held-echo and held-show, by the launcher's start and the bus's (an action has only the bus's route); a react unit test of the four held orders against a fake host.
  - Remote job 20261222-194834-5665.
- 2026-12-22T19:59Z Job 20261222-194834-5665 at 2bff8452: lifetime 45 PASS, 0 FAIL in each round; launches and closing 39 PASS, 0 FAIL; react unit tests 16 of 16.
  - Its comparison with main did not run: git could not check out in that slot, which is also why it ended with exit 128.
  - The apps coordinator found a gap (#2971): Files registers onLaunch before the first commit, so a second activate reached it before the close was told.
  - c3e25ba1 fixes it: launches are held from the close itself, and a commit with no <Window> releases them. The unit test now covers Files' order.
  - Job 20261222-195941-a21a.
- 2026-12-22T20:01Z The fix is in its third form (c3e25ba1): an early close holds the launches that come after it until the app has been told, by its first commit's window or not at all when that commit has none. Found by the apps side: Files registers its launch handler before its first commit, and the second form let an activate reach it before the close was told.
  - The apps side's probe with the real Files start passes on c3e25ba1 (8 of 8 unit cases, 4 of 4 Files sequences); it failed on the second form.
  - Read whole by the coordinator, design accepted, three cases asked before the run: the hold must end when the holding window is unmounted before it was told; strict mode's double mount; three pieces of state that should live with the rest.
- 2026-12-22T20:04Z Job 20261222-195941-a21a passed at c3e25ba1: react unit tests 20 of 20; lifetime 45 PASS, 0 FAIL in each round; launches and closing 39 PASS, 0 FAIL.
  - Landing head 52a06db3 (main merged), pushed with [x86_64-now]: kit workflow run 51156778952; the desktop run 51156778871 passed.
  - Head sent to the apps coordinator for early.py.
- 2026-12-22T20:07Z The kit coordinator's three points (#2994), in 09184387:
  - the close stays the thread's until a <Window> has really told it, so strict mode's second mount tells it once;
  - the wait ends when the <Window> to be told is removed first;
  - the hold's state is on the thread's object.
  - Unit cases under StrictMode, and for a Window removed before it told. Remote job 20261222-200726-4ff3.
- 2026-12-22T20:07Z The coordinator's three cases are done (09184387) and read: an early close stays with the app until a window has really told it, so strict mode's double mount tells it once and asks for no window; a window removed before it told ends the wait; the state lives with the rest of the window's. The apps side's probes passed on the head before these; they run again on the final one.
- 2026-12-22T20:09Z The apps side accepts the sources at 09184387: the original test five of five on a real compositor, four orders with the real Files start (full component and minimal view), 26 of 26 unit tests with the strict mode and early removal cases.
- 2026-12-22T20:14Z Job 20261222-200726-4ff3 passed at 09184387: lifetime 45 PASS, 0 FAIL in each round; launches and closing 39 PASS, 0 FAIL; held-order unit cases passed. The apps side accepted 09184387 (#3010).
  - Landing head 9517a7ef, pushed with [x86_64-now]: kit run 51158887700.
- 2026-12-22T20:34Z The landing run (51158887700 on 9517a7ef) is green and read by the coordinator: the 14 early-close cases under both compositors on arm64 and under the reference compositor on x86_64, the reconciler's 26 unit cases, no failure. It does not land yet: the memory fix landed on main meanwhile and both changed the lifetime check's two test files. The agent merges main, keeps both sides and runs the lifetime part on the merged tree in one remote job; the coordinator lands on that.
- 2026-12-22T20:35Z Run 51158887700 on 9517a7ef: green on every job, 0 FAIL; the kit coordinator read it. It does not land as is because main moved: the memory fix (88012e40) conflicts in the lifetime test app and check.
  - Merged main, both sides kept (e9643a19); remote job 20261222-203520-a9a0 on the merged tree.
- 2026-12-22T20:45Z Job 20261222-203520-a9a0 passed on the merged tree e9643a19:
  - react unit tests 26 of 26, the 14 early-close cases among them;
  - lifetime 47 PASS, 0 FAIL in each round (45 plus main's 2 memory checks), 71 s;
  - launches and closing 39 PASS, 0 FAIL.
  - Head and counts sent to the kit coordinator for the landing.
- 2026-12-22T20:45Z checked: The fix, with the kept window state consistent after such a close
- 2026-12-22T20:46Z done
- 2026-12-22T21:54Z The follow-up fix is on main as 538f62e8: an app whose first render shows no window opens none (no flash of an empty window), and a window can start hidden. From run 51170974280, read by the coordinator: both architectures green, 0 failures; the three new early-close lines pass under both compositors.

## Result

On main as 2eaf47ee.

A window the person closes before the app has claimed it is now told to the app as a close, and launches that arrive between that close and the app being told wait in order and are delivered after.

Read by the coordinator in run 51158887700 (both architectures, no failure; the 14 early-close cases under both compositors on arm64, under the reference compositor on x86_64; the reconciler's 26 unit cases). The memory fix had changed the same two test files on main: merged keeping both, and the merged tree's lifetime part (47 lines, twice), launches and closing (39) pass in a remote job.

The apps coordinator accepted the same revision with its own Files probes. The commit is sent to the apps and OS coordinators for Files in the image.
