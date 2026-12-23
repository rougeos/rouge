---
id: T348
title: Checks: shape.probe's closed-before-window races on its own log
status: done
owner: painter agent
area: kit
created: 2026-12-21
updated: 2026-12-22T16:58Z
---

## Goal

A behaviour check races on its own event log.

shape.probe.answered.closed-before-window failed once on 2026-12-21 (kit run 50797330127, first attempt, on a branch that does not touch it): the check's proxy logged "2 open" and "1 closed" within the same millisecond, in the wrong order. On the re-run the same timings came in the right order and it passed.

A check that fails by the order of two lines written in one millisecond costs a re-run each time and teaches people to re-run.

## Done when

- [ ] The check judges the order by something that cannot tie (a sequence number from the proxy, or the events themselves), seen to pass 20 times in a row

## Log

- 2026-12-22T15:23Z Seen again, reported by the apps coordinator, 2026-12-22: run 51071191695 on a branch that changes only tests under apps/, behaviour-2, shape.probe.answered.closed-before-window: 0.037 s 1 open, 0.038 s 2 open, 0.038 s 1 closed. No other failure in that job. A second sighting of the same shape; counted here.
- 2026-12-22T15:24Z assigned: painter agent
- 2026-12-22T15:24Z started
- 2026-12-22T15:27Z Cause, from the check's code (shape.py, Proxy) and the log: the proxy notes connection 1's close from its reading thread (recv returns empty) and connection 2's open from its accepting thread.
  - The app closes the probe's connection before it connects the window's (backend-rune shape.rs: the probe's Connection is dropped when wl::probe returns, before window.rs opens the window), but within microseconds, so both threads wake together and either may append first. The log 0.038 s 2 open, 0.038 s 1 closed is that: the accepting thread ran first.
  - Fix (f9518042, branch kit/t348-shape-probe, [skip ci]): at each accept, every earlier connection whose client has already hung up (POLLRDHUP, set in the kernel by the client's close, before its connect) is noted closed first, under one lock with every other note; a close is noted once; the compositor closing first is told apart. The check judges by place in the list, not by time. No sleep, no bound.
  - Proof running on the remote machine (20261222-152731-a001), 4 CPUs as a runner: main's check and the fix 30 times each, and each with a 5 ms delay put in the reading thread (5 runs each), which forces the race.
- 2026-12-22T15:44Z Proof, remote run 20261222-152731-a001 at f9518042, 4 CPUs (taskset), as a runner:
  - main's check, 30 runs: 0 failures. The race was not reproduced naturally in 30 (two sightings in CI so far).
  - main's check with a 5 ms delay put in the reading thread before it notes the close (forces the race): 5 of 5 runs fail closed-before-window, e.g. 0.024 s 2 open, 0.024 s 1 closed, the CI failure's shape.
  - the fix with the same delay: 5 of 5 pass, 1 closed noted before 2 open (from the kernel's hang-up at accept).
  - the fix, 30 runs: 0 failures, 47 PASS each. behaviour.sh --only shape on the fix: 47 PASS, 0 FAIL.
  - The 30-run counts are run by hand of shape.py (the part's run()), in one session; the delayed variants were scratch copies, not committed.
- 2026-12-22T15:49Z Remote leftovers: none of mine on the slot (the script wrote to the container's /tmp only). Reported to the coordinator; waiting for its review.
- 2026-12-22T15:49Z Landed on main, test file only, [skip ci]. Read by the coordinator: the check still fails when the app keeps its probe connection while it opens the window's (connection 1 is not hung up when 2 is accepted), and no longer when two threads of the check's own proxy note a close and an open microseconds apart.
  - Proof read: on the remote machine at 4 CPUs, main's check with the race forced fails 5 of 5 in the form of the CI failure, the fix passes 5 of 5 with the same delay and 30 of 30 without.
  - Left open until a run on main has passed with it.
- 2026-12-22T16:58Z done

## Result

On main as c1572c0a. Main's run 51111452443 (61d1c92b) is green on arm64, x86_64 and macOS, read by the coordinator: behaviour 332, 359, 584 and 457 PASS, pictures 672, conformance 252, nothing failed, nothing unjudged.
Its shape lines pass there (the silent and the answered probe, the region at scale 2, the window elsewhere unchanged).
