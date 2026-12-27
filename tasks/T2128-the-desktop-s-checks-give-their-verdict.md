---
id: T2128
title: The desktop's checks give their verdict in half the time
status: in-progress
owner: t2128-shorter-checks
area: kit
created: 2026-12-27
updated: 2026-12-27T16:46Z
parent: T1394
---

## Goal

The workflow `desktop` takes 24 minutes from its start to its verdict, where our own rules say about 15. Every version of the desktop waits for it, and most repairs of the compositor do.

Measured for the performance review (T1394), and not to be measured again:

- The steps take 4,350 seconds on one processor type, one after the other in each of four parts.
- 30 % of that are fixed sleeps, 18 % the pauses between two looks. One step, `modes`, sleeps 150 of its 275 seconds.
- Each part builds the compositor for itself, 90 to 180 seconds.

The way: the compositor is built once for a processor type and handed on, eight parts instead of four, and the sleeps of the four worst steps become a wait for the thing they stand for. A sleep that shows that nothing happens stays.

## Done when

- [ ] From the start of the workflow desktop to its verdict: 12 minutes or less on main, on both processor types, read from three runs
- [ ] The number of PASS lines for a processor type is what it was before, and no check is loosened or left out
- [ ] Each step whose fixed sleeps were replaced was seen red again with one of its own faults, and is green 20 times in a row on a hosted runner of each type
- [ ] agents/ci.md, AGENTS.md and the compositor's README give the measured time

## Log

- 2026-12-27T16:40Z assigned: t2128-shorter-checks
- 2026-12-27T16:42Z started
- 2026-12-27T16:43Z Commits 012f4f730 (build once, hand on; unit and clippy in their own job) and 60ea7f20f (eight parts, table from run 52132740676) pushed; a whole run on both types started by hand.
- 2026-12-27T16:46Z Commit 3 (modes, cursor_pictures wait for the clients' sync) pushed; trial of the two steps started on hosted runners, arm64 and x86_64.
