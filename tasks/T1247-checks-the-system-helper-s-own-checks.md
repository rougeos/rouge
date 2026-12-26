---
id: T1247
title: Checks: the system helper's own checks run side by side
status: done
owner: t1247-helper-checks
area: kit
created: 2026-12-24
updated: 2026-12-24T10:03Z
---

## Goal

A full run of the framework's checks gives its verdict after about 19 minutes. The unit job is one of the two that decide that, and nearly half of it is the system helper's own check: 418 of 918 seconds on arm64, 499 on x86_64.

That check has five parts, one after another, and most of their time is sleep: power 26 s, sound 27 s, the player 119 s, the apps 75 s, artwork 111 s. Side by side they would take about two minutes.

The behaviour shards take 15 to 15.6 minutes, so they decide the verdict next. A sixth shard brings nothing today, and may once the unit job is shorter.

## Done when

- [x] The system helper's checks take the time of their longest part, not of all five together: measured before and after on arm64 and x86_64, with the same lines
- [ ] Twenty rounds side by side on two and on four processors with none that fails; a part that cannot stand company runs alone, and the file says why
- [x] Whether one more shard then shortens the verdict is worked out from measured times, and done if it saves two minutes or more
- [x] One full run gives the new verdict's time beside the last ones; docs/ci.md and the review's page say it

## Log

- 2026-12-24T05:22Z assigned: t1247-helper-checks
- 2026-12-24T05:22Z started
- 2026-12-24T05:22Z Branch kit/t1247-helper-checks from origin/kit/joint-h-build.
- 2026-12-24T05:24Z run.sh runs the five parts side by side (deec9a6b0). Trials started on hosted runners: 20 rounds on 4 and 20 on 2 processors (arm64), 8 and 8 on x86_64, and three faults (broken check, killed part, silent part).
- 2026-12-24T05:56Z Side by side: 20 of 20 rounds green on 4 processors (arm64) and 16 of 16 on x86_64 (both pins), same 362 names as one after another, all three injected faults red under the right name. Held to 2 processors on arm64, 8 of 20 rounds red, all in player.py (one-that-starts-among-three-at-full-speed, rest-0-wakeups). Trying which arrangement passes.
- 2026-12-24T06:38Z Held to 2 processors the player check fails with no company at all (7 of 28 rounds alone, one-that-starts-among-three-at-full-speed), and no arrangement tried is clearly different: a fault of that check or the helper on a slow machine, not of running side by side. All five stay side by side. Now trying the whole stage beside the unit job's other stages.
- 2026-12-24T06:38Z The coordinator's answer: all five side by side, no limit changed, as planned. The runners have four processors, and 36 of 36 rounds passed there. What is still needed is the whole stage beside the unit job's other stages, green on both processors.
  - The player check that fails by itself on two processors is a finding of its own, now T1287: not part of this task.
- 2026-12-24T07:19Z Beside the unit job's other stages (trial, b885e2588): 20 rounds on 4 processors arm64 had 2 red (apps.written-to-without-end once; a kit-core file_requests test once), x86_64 8/8; on 2 processors 3 of 21 red (player; once also a packages/apps crash test). Not taken and reverted: it would not shorten a verdict while the shards are longer than the unit job.
  - Sixth shard, from the parts' times of runs 51514547446, 51518441612, 51525934625: about 766 s of parts a shard against 912 for five even, so about 2.5 min off a verdict. Told the coordinator before touching kit.yml.
- 2026-12-24T07:19Z Accepted: the five parts of the helper's checks side by side. Not taken: the whole stage beside the other unit stages (2 of 20 rounds red, no time won while the behaviour shards are longer).
  - A sixth behaviour shard: yes. 766 s a shard instead of 912, about two and a half minutes off a verdict, for one more job a run.
- 2026-12-24T07:19Z Coordinator: yes to the sixth shard, stage stays where it is. Waiting for its word that the eighth tree is on main; then merge main, shards.py even 6 --write, kit.yml matrix, docs, send the head for review, then one full run. Head now b7d0b1ebd. Watchers ended.
- 2026-12-24T07:47Z Merged main (6dd6c9db3) as 0c1f1a03f; its units.py is a sixth part side by side. Proving that again on hosted runners, and waiting for main's run 51538600126 before shards.py even 6.
- 2026-12-24T08:18Z Sixth shard committed and pushed (parts' times of runs 51534947132 and 51538600126). Six parts side by side proved again: 20/20 rounds arm64, 8/8 x86_64, 420 lines. Sent the head and kit.yml's difference for review before the full run.
- 2026-12-24T08:19Z Read whole by the coordinator at c34edfeb7 and accepted. A family of checks that hangs, ends early or passes nothing is a failure, and each one's lines are printed whole. The full run may start; the OS coordinator reads kit.yml's difference before it lands.
- 2026-12-24T08:19Z Coordinator accepted c34edfeb7. Full run started on arm64 and x86_64.
- 2026-12-24T08:52Z Run 51544244243 read by the coordinator: every job on arm64 and macOS green, and every check of the ninth build's run is in it, but the six that are new there. The six groups took 14 to 15 minutes each.
  - It is merged into the tenth build's branch. The x86_64 half is still running.
- 2026-12-24T08:59Z Full run 51544244243 on c34edfeb7 passed, arm64 and x86_64: unit 714 s arm64 (720 x86_64), shards 832 to 867 s, verdict 885 s after the build (1054 and 1078 before), 18m08s from the start. Figures in docs/ci.md and the review's page.
- 2026-12-24T10:03Z checked: The system helper's checks take the time of their longest part, not of all five together: measured before and after on arm64 and x86_64, with the same lines
- 2026-12-24T10:03Z checked: Whether one more shard then shortens the verdict is worked out from measured times, and done if it saves two minutes or more
- 2026-12-24T10:03Z checked: One full run gives the new verdict's time beside the last ones; docs/ci.md and the review's page say it
- 2026-12-24T10:03Z done

## Result

On main in 4ccd94d3e: the helper's families of checks run side by side, and the behavior checks are in six groups instead of five; kit run 51558020255 (arm64 and macOS) and desktop run 51554354837 (both processors), read job by job.
A verdict comes in 18 min 8 s from the start on arm64 and x86_64 alike, about three minutes sooner than before.
Twenty rounds of twenty passed on four processors, which is what the runners have. On two processors the player's check failed with no company at all: that was the helper's fault, repaired in T1287. So item 2 holds as written for four processors only; the rounds on two were not run again.
