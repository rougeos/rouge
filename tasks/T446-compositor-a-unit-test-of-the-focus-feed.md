---
id: T446
title: Compositor: a unit test of the focus feed fails now and then (a hang-up not seen at once)
status: in-progress
owner: resume agent
area: kit
created: 2026-12-22
updated: 2026-12-22T07:27Z
---

## Goal

One unit test of the compositor's focus feed failed once on main (desktop run 50996225567, on the commit that holds the resume fix, which does not touch it): a_hang_up_drops_the_end_even_with_nothing_to_write expected the feed's end to be dropped right after the piece's end was closed, and found it kept.

The same test passed on every run before, so it is a race in the check or in what it checks.

The coordinator's guess, to prove or refute: the tests run in parallel, and another test starts a child process at that moment. Between its fork and its exec the child holds a copy of the piece's end, so the close is not yet a hang-up. If so, the same can happen in the running compositor each time it starts a piece, and what matters is that the dead end is then dropped at the next wake and not kept for ever.

## Done when

- [ ] The cause is named from a reproduction, not a guess: the test made to fail on demand.
- [ ] Said plainly: can the running compositor keep a dead feed end for ever, or only until the next thing it sends? If for ever, fixed in the compositor; if not, the test fixed so that it judges what is guaranteed.
- [ ] The test passes 200 times in a row beside the tests that start processes; the desktop workflow green on the exact head.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-22T07:24Z started
- 2026-12-22T07:27Z Resume agent: the race reproduced on demand, in a scratch program on the remote build machine with the feed's pair() and hung_up() as they are, and a second thread that forks children which make a few system calls and _exit, as the two forking unit tests do (feed.rs's 'a closed end is an error', shell.rs's 'a socket end on 0 to 2').
  - Without the forking thread: 20,000 closes, every one a hang-up at once.
  - With it (about 1,400 forks): 822 and 900 of 20,000 closes were not a hang-up at once. A forked child held a copy of the piece's end between its fork and its _exit.
  - Every one of those became a hang-up by the time poll woke, which is what the loop waits for (the longest wait under 1 ms).
  - So the unit test asked for the hang-up before it could be due. On the failing run, a_hang_up_drops_the_end_even_with_nothing_to_write found the end kept (Done, not Drop) for that reason. The tests in the same binary run in parallel, and two of them fork the whole test process.
