---
id: T311
title: Services test SV11: the masked case fails at random
status: in-progress
owner: coordinator
area: os
created: 2026-12-21
updated: 2026-12-21T08:54Z
---

## Goal

The services test SV11 failed once on main (run 50756343822, 2026-12-21) in its third case, the area's service masked: the call was refused and nothing was written, as it must be, but systemd's line for the failed start job, which the test waits for, was not in the journal after the call; only the socket's 'Failed with result resources' was.

It had passed in four runs before. A random red run on main holds the lab tag and, since today, the dev image's publishing.

Wanted: the cause, shown by repeating the case in a VM until it is seen, and a check that judges what the case is about (the call refused, the service never started, nothing written) without depending on which of systemd's lines arrives.

## Done when

- [ ] The cause named with its evidence: the case repeated in a VM until the failing form is seen, or 60 times without it and the run's journal read
- [ ] SV11's third case passes 60 times in a row in a VM and on a branch run; its behaviour checks unchanged

## Log

- 2026-12-21T08:50Z started
- 2026-12-21T08:51Z Started. Worktree build/worktrees/sv11 on base/sv11-flake from main 92b77c11. My earlier VM stopped; making one VM from run 50756343822 (bd70f9ac, the failing run; its images built) in its place.
- 2026-12-21T08:54Z Finding 1, from the failing run report (journal-SV.log): the line the test waited for IS in the journal, at 40.890788, and the socket line it did see at 40.891641, 0.85 ms later. So the line was written and stamped after the call but fell before the window: the window starts at time.time() rounded to the millisecond (up to 0.5 ms later), and in case c PID 1 logs the failure the moment the call connects, unlike a and b, where a start attempt comes first. To confirm in the VM with the entries own timestamps against t0.
