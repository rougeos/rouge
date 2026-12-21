---
id: T063
title: Builds: run the tests side by side, 90 minutes down to about 50
status: done
owner: ci agent
area: os
created: 2026-12-17
updated: 2026-12-17T08:17Z
---

## Goal

Every OS change waits about 90 minutes for its build to pass: about 25 minutes to build the images, then 65 minutes for one job that runs the integrity tests one after another (measured on eight recent builds, 2026-12-17).

The short account tests take about 50 minutes, also in one job.

Run these tests as several jobs side by side, so that a build finishes in about 50 minutes or less, without dropping or weakening any test.

## Done when

- [x] Time per test measured from recent runs, and the grouping chosen from it
- [x] Integrity tests run as parallel jobs with one combined verdict; the same tests, the same results files
- [x] Short account tests likewise, if they are then the longest job
- [x] A build on the branch passes; total time recorded before and after
- [x] Reviewed and merged to main by the coordinator

## Log

- 2026-12-17T05:12Z started
- 2026-12-17T05:15Z Measured three recent base runs (49958575191, 49944737192, 49950381186).
  - Integrity job 59-66 min: setup about 23 min (prepare 2, download 1-2, load both images 4, seal five times 6-8, install three disks 5-7), tests 41-44 min.
  - Per test (s): B0 102-147, S1 36-86, V1 56-76, P0 136-143, E1 47-62, SL1 142-150, SL2 131-155, SL3 133-147, T1 482, T2 40-54, T3 242, T4 363, T5 121, T6 122, T7 141-149, T8 23-31, T10 23-30, U1 86-118.
  - Accounts short: setup about 11 min, parts (s) A 144-156, B-power 352-400, B-restart 142-168, B-frontend 137-149, CDE 235-266, F 295-339, P-power 658-753, P-kill 279-291.
  - Updates job 32-39 min; x86_64 image job 25 min.
- 2026-12-17T05:17Z Grouping chosen: integrity in three parallel jobs (boot: B0 S1 E1 T10 P0 SL3 U1 with the product and image B disks; tamper-1: T1 T4 T2 T8 V1; tamper-2: T3 T7 T5 T6 SL1 SL2 plus the sealing determinism check), each about 12-17 min of tests plus about 10 min of setup;
  - one table in os/tests/integrity_groups.py checked against the test list by a plan job; a verdict job merges into the one report-integrity-x86_64.
  - Short account test split into three jobs (P-power+A; B-power+F+B-frontend; P-kill+CDE+B-restart). Pushed fa52c46 to base/ci-parallel; waiting for its base run.
- 2026-12-17T05:48Z Waiting on run 49982495551: both image jobs still building after 35 min (usually 18-28); not my change (no image input changed beyond os/tests), likely a cache miss for main's newer commits.
  - The test-phase timing is what this task measures.
- 2026-12-17T05:59Z Updates job measured (run 49958575191, 35 min): prepare 2.3 min, download 1.5, variants 1, seal 9.6 (five seals of about 115 s, one after another), install A and fill the registry 5, tests 15: F-hang 7.5 min, F-noroot 1.4, M-ours 0.8, M-kernel 0.9, S-ABCA 1.8, S-ABCA-same-manifest 1.8, S-ABA 0.9.
  - Each test starts from its own overlay of disk A, so they are independent: plan is two jobs, F (seals a, hang, noroot) and M+S (seals a, ours, kernel; a2 made from a), each about 21-24 min.
  - To do after the first green run.
- 2026-12-17T07:21Z Run 49982495551 (fa52c46): every test job passed;
  - the integrity verdict job failed on its own bug (its argument parsing rejected the group folders on the runner's Python 3.12; reproduced on 3.9, fixed).
  - Image jobs took 76 min (x86_64) and 91 min (aarch64) because the kernel was rebuilt after the Nvidia merge, so compare the test stage: integrity groups boot 30.3 min (tests 689 s), tamper-1 26.7 (959 s), tamper-2 28.6 (892 s), against 59-67 min for the one job before;
  - account jobs short-1 28.7, short-2 29.8, short-3 23.2, O 19.6, against 49-58 for short before. All 26 integrity results pass or recorded as before; sealing deterministic.
  - Tests started 15 min after the x86_64 image because they waited for aarch64: fixed in the next push (one image job per architecture, steps shared).
- 2026-12-17T07:22Z Run 49982495551 ended: updates passed in 32.3 min (the longest test job; integrity verdict failed only on the parsing bug).
  - Pushed ab79f0a with the parsing fix, the updates split into two jobs (F; M and S) with a verdict, and one image job per architecture so the x86_64 tests no longer wait for aarch64.
- 2026-12-17T08:15Z Run 50000046270 (ab79f0a) green: 52.9 min from push to end (before: 84-90 min on runs 49958575191, 49944737192, 49950381186). x86_64 image 20.3 min;
  - the tests start at once (aarch64 finished 6 min later and no longer holds them). Test jobs: integrity boot 32.1 min (tests 612 s), tamper-1 27.9 (957 s), tamper-2 26.1 (902 s);
  - accounts short-1 25.6, short-2 24.6, short-3 23.2, O 16.5; updates F 26.1, MS 22.0;
  - verdicts under 10 s each. 26 integrity results (all pass or recorded, as before), sealing deterministic, 7 update results pass, every account part pass.
  - The longest job is now integrity boot, because it also seals and installs the product image and image B; moving SL3 to tamper-2 would even them out by about 2 min.
- 2026-12-17T08:15Z checked: Time per test measured from recent runs, and the grouping chosen from it
- 2026-12-17T08:15Z checked: Integrity tests run as parallel jobs with one combined verdict; the same tests, the same results files
- 2026-12-17T08:15Z checked: Short account tests likewise, if they are then the longest job
- 2026-12-17T08:15Z checked: A build on the branch passes; total time recorded before and after
- 2026-12-17T08:16Z checked: Reviewed and merged to main by the coordinator
- 2026-12-17T08:17Z done

## Result

Merged to main as 13cbb69 after reading the green run (50000046270) and the diff: a base run takes about 53 minutes from push to finish, from 84 to 90.

Integrity runs as three groups and a verdict, short accounts as three jobs, updates as two jobs and a verdict; the x86_64 tests no longer wait for the aarch64 image.

Not yet exercised on GitHub: a hand rerun with 'only', and a failing test through the verdict (checked locally). Main's own first run on the merge is 50008435163.
