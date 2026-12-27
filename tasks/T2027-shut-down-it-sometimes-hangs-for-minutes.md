---
id: T2027
title: Shut-down: it sometimes hangs for minutes with three services waiting
status: in-progress
owner: t178-room
area: os
created: 2026-12-27
updated: 2026-12-27T11:45Z
---

## Goal

Now and then a shut-down of the test machine hangs. It was seen once, in the accounts part B-restart of run 52088590563, among the reports of some dozens of runs.

What is known:
- The account service had signed everybody out and ended cleanly within 0.1 s. No folder was being resized.
- After that three stop jobs stood still: the memory guard (its step after the stop), the rule on programs from outside the system (its stop command), and the idle sleep guard.
- 20 s after the shut-down began the login service did not answer the idle guard any more.
- After 120 s the test gave up, so the kernel's own report on blocked tasks had not come yet.

A person would see a computer that takes three minutes to switch off. Nobody knows the cause.

## Done when

- [ ] When a shut-down hangs in a test, the test's report holds what every task of the machine waits for (the kernel's own list), taken before the test gives up
- [ ] Part B-restart is repeated on one image often enough to say how often it hangs, on the landing branch and on an image of main without T178
- [ ] The cause is named with evidence and repaired, or, if it never comes again, the task says so with the number of tries

## Log

- 2026-12-27T10:40Z started
- 2026-12-27T11:09Z A machine still on its way down (30 s and 100 s; a restart 60 s and 130 s) is now asked over the serial line for what its tasks wait for, in every VM test.
  - Shown in a small VM with a stop made to hang: the blocked tasks and all stacks are in the serial log.
  - On base/stop-hang (from main) and base/stop-hang-land (from the landing branch), test code only, for the repeats.
- 2026-12-27T11:12Z Six repeats of part B-restart on the landing branch's image: none hung, each shut-down took 1.5 to 1.9 s (runs 52096340149 to 52096353855). So it is one in eight there so far. Ten more run with the new record of what every task waits for, five on this image and five on main's.
- 2026-12-27T11:45Z Repeats of part B-restart so far, none hung:
  - 6 on the landing branch's image without the capture (runs 52096340149 to 52096353855).
  - 10 with it, 5 on each image. One (52099526147) failed only RT-B-restart: a 6.0 s sign-in on a slow runner disk, not a hang.
  - Ten more are started.
