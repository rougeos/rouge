---
id: T446
title: Compositor: a unit test of the focus feed fails now and then (a hang-up not seen at once)
status: done
owner: resume agent
area: kit
created: 2026-12-22
updated: 2026-12-22T07:49Z
---

## Goal

One unit test of the compositor's focus feed failed once on main (desktop run 50996225567, on the commit that holds the resume fix, which does not touch it): a_hang_up_drops_the_end_even_with_nothing_to_write expected the feed's end to be dropped right after the piece's end was closed, and found it kept.

The same test passed on every run before, so it is a race in the check or in what it checks.

The coordinator's guess, to prove or refute: the tests run in parallel, and another test starts a child process at that moment. Between its fork and its exec the child holds a copy of the piece's end, so the close is not yet a hang-up. If so, the same can happen in the running compositor each time it starts a piece, and what matters is that the dead end is then dropped at the next wake and not kept for ever.

## Done when

- [x] The cause is named from a reproduction, not a guess: the test made to fail on demand.
- [x] Said plainly: can the running compositor keep a dead feed end for ever, or only until the next thing it sends? If for ever, fixed in the compositor; if not, the test fixed so that it judges what is guaranteed.
- [x] The test passes 200 times in a row beside the tests that start processes; the desktop workflow green on the exact head.
- [x] Checked by the coordinator and on main.

## Log

- 2026-12-22T07:24Z started
- 2026-12-22T07:27Z Resume agent: the race reproduced on demand, in a scratch program on the remote build machine with the feed's pair() and hung_up() as they are, and a second thread that forks children which make a few system calls and _exit, as the two forking unit tests do (feed.rs's 'a closed end is an error', shell.rs's 'a socket end on 0 to 2').
  - Without the forking thread: 20,000 closes, every one a hang-up at once.
  - With it (about 1,400 forks): 822 and 900 of 20,000 closes were not a hang-up at once. A forked child held a copy of the piece's end between its fork and its _exit.
  - Every one of those became a hang-up by the time poll woke, which is what the loop waits for (the longest wait under 1 ms).
  - So the unit test asked for the hang-up before it could be due. On the failing run, a_hang_up_drops_the_end_even_with_nothing_to_write found the end kept (Done, not Drop) for that reason. The tests in the same binary run in parallel, and two of them fork the whole test process.
- 2026-12-22T07:28Z Resume agent: the product question, answered from the code.
  - The running compositor cannot keep a dead feed end for ever. Copies of a piece's end exist only in the piece and, between a fork and its exec, in the piece's own children; the compositor drops its copy right after the spawn, and the launcher marks the end close-on-exec. Once the last copy closes, the kernel reports the hang-up.
  - A watch that is set (the socket was full) is level-triggered, so it wakes then and on_writable drops the end.
  - With no watch set, the end goes at the next line sent, or when the piece's process ends (died() detaches the feed). This is the bound the module comment already states.
  - So the test is what was wrong. On kit/t446-feed-test (5bcdc93a), feed.rs's tests now wait for the wake the close brings (bounded at 5 s), never ask for the hang-up at once.
  - A new test makes sure of the copy case: a copy open is no hang-up and wakes nothing on a full socket; its close wakes the watch and the end is dropped.
  - The forked child of 'a closed end is an error' also waits for the hang-up before its write, for the same reason.
  - For this branch only, the workflow runs the whole unit suite 200 times in a row; that loop comes out before landing.
- 2026-12-22T07:36Z Resume agent: desktop run 51000458576 on 5bcdc93a is green, read line by line.
  - Unit tests: 71 passed, among them the new feed test.
  - 'T446: 200 runs of the whole suite in a row passed', in 13 s. The whole suite each time, so beside the two tests that fork.
  - Headless check: parts 1 to 4 ran 21, 21, 18 and 19 of the 79 steps, each 'PASS: 0 failed'.
  - The 200-run loop is taken out again (head 7 lines below); a run on that exact head follows.
  - Not measured: how often main's version of the test failed in that same loop. The reproduction's rate (about 4% of closes with a forking thread) is from the scratch program.
- 2026-12-22T07:46Z Resume agent: desktop run 51001913279 on the exact head 211317c2 (feed.rs's tests only against main; the 200-run loop taken out) is green.
  - Unit tests: 71 passed.
  - Clippy: clean.
  - Headless check: parts 1 to 4 each 'PASS: 0 failed'.
  - One UNJUDGED in part 3: the gles frame-time step, 'the machine is loaded' (mean 2.58 ms, p95 3.07 ms against a 16.7 ms bound, 4.0 free cores, waited 17% of the time). It is not judged, so it is not a pass. It is a drawing step this branch does not touch (the change is test code in feed.rs).
  - Ready for the coordinator.
- 2026-12-22T07:46Z checked: The cause is named from a reproduction, not a guess: the test made to fail on demand.
- 2026-12-22T07:46Z checked: Said plainly: can the running compositor keep a dead feed end for ever, or only until the next thing it sends? If for ever, fixed in the compositor; if not, the test fixed so that it judges what is guaranteed.
- 2026-12-22T07:46Z checked: The test passes 200 times in a row beside the tests that start processes; the desktop workflow green on the exact head.
- 2026-12-22T07:49Z On main (d28ab7ff, from kit/t446-feed-test at 211317c2). Read by the coordinator: the diff (tests only, 42 lines in feed.rs) and desktop run 51001913279 on that head: 71 unit tests passed, the three feed tests among them, the four parts green.
  - Cause, reproduced by the agent: two tests of the same binary fork it, and their child holds a copy of every descriptor until it exits, so a close was not a hang-up at once in about 4% of cases with a thread forking beside it; every one was a hang-up by the wake.
  - The product question: the running compositor cannot keep a dead end forever. Its watch is level-triggered and wakes at the last close; with no watch set, the end goes at the next line sent or when the piece exits. So the compositor is unchanged.
  - One step of the run was UNJUDGED (the gles frame time, on a loaded runner), a step this change does not touch.
  - 200 runs of the whole suite in a row passed in a temporary loop (run 51000458576, reported by the agent; not read by the coordinator).
- 2026-12-22T07:49Z checked: The cause is named from a reproduction, not a guess: the test made to fail on demand.
- 2026-12-22T07:49Z checked: Said plainly: can the running compositor keep a dead feed end for ever, or only until the next thing it sends? If for ever, fixed in the compositor; if not, the test fixed so that it judges what is guaranteed.
- 2026-12-22T07:49Z checked: The test passes 200 times in a row beside the tests that start processes; the desktop workflow green on the exact head.
- 2026-12-22T07:49Z checked: Checked by the coordinator and on main.
- 2026-12-22T07:49Z done

## Result

On main since 2026-12-21 (d28ab7ff): the feed's unit tests ask for a hang-up at the wake it brings, as the compositor's loop does, and no longer fail now and then.

The cause was the tests, not the compositor: two tests of the same binary fork it, and the child holds a copy of every descriptor until it exits, so a close was not always a hang-up at once.

The running compositor cannot keep a dead end forever: its watch wakes at the last close, and without a watch the end goes at the next line sent or when the piece exits.

Read by the coordinator: the diff and desktop run 51001913279 on the landed head (71 unit tests passed).
