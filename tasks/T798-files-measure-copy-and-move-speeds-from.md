---
id: T798
title: Files — Measure copy and move speeds from actual progress
status: done
owner: Files transfer progress agent
area: apps
created: 2026-12-23
updated: 2026-12-23T15:03Z
parent: T797
---

## Goal

Use one transfer ID across all presentations. Measure completed bytes over monotonic time. Calculate a recent rate per transfer and a total across simultaneous transfers without counting a popped-out transfer twice. Make transitions between discovery, byte copying, finalizing and completion explicit.

## Done when

- [x] Exercise bursts, zero bytes, unknown totals, idle stalls, clock irregularities, failures and completion. Avoid fake percentages or speeds during same-volume rename. Measure updates with a bounded history.
- [x] Demonstrate actual byte counts from a generated local copy and an instant move in an isolated directory. Check cancellation, existing targets and loss of a source without touching personal files. Keep production filesystem policy with Kit.

## Log

- 2026-12-23T12:19Z started: Measuring Files transfer progress separately from the T797 presentation and the T800 filesystem work.
- 2026-12-23T12:20Z Agreed on one observation format with T797 and the Apps coordinator.
  - Each transfer has an ID, phase, written byte count and optional total. Presentation details stay separate.
  - A same-volume rename has no byte total, fraction or rate. A measured stall can report zero.
- 2026-12-23T12:21Z Using a two-second rate window with samples combined in 100 ms intervals. Elapsed time starts with the first copying sample.
  - The final byte measures data written. Only a completed phase reports success.
- 2026-12-23T12:22Z The meter now keeps one history per transfer ID. The two-second smoothing window is a trial.
  - Individual rates remain available if a new copy has too little information for a combined speed.
- 2026-12-23T12:23Z The first Files TypeScript check passed using the existing workspace dependencies.
- 2026-12-23T12:23Z The first focused run passed six of seven checks. A burst after a quiet period could appear faster as an older reading aged out.
  - I will weight the interval that crosses the window boundary and test uneven reporting times.
- 2026-12-23T12:24Z All seven progress checks pass with the revised window.
  - A burst of 2,000 bytes after a two-second pause now reads 1,000 B/s across the window, then 500 B/s and zero without another callback.
- 2026-12-23T12:25Z All twelve focused checks passed. The generated copy reported 524,325 bytes at 123,067,726 B/s before finalizing, with identical contents.
  - A same-volume rename kept the device and inode in 0.394 ms and showed no byte progress or rate.
  - Cancellation after a write kept the source. An existing target retained its contents. A missing source produced no written bytes. All fixtures were removed.
- 2026-12-23T12:25Z checked: Demonstrate actual byte counts from a generated local copy and an instant move in an isolated directory. Check cancellation, existing targets and loss of a source without touching personal files. Keep production filesystem policy with Kit.
- 2026-12-23T12:26Z With eight active copies and 100,000 updates, history peaked at 22 samples per copy and cleared on completion.
  - Median and 95th percentile batch averages were 0.142 and 0.418 µs per update, 5.326 and 29.848 µs for a snapshot of all eight.
  - Measured 100 batches of 1,000 after 10 warm-up batches. These are local measurements of the meter alone.
- 2026-12-23T12:26Z checked: Exercise bursts, zero bytes, unknown totals, idle stalls, clock irregularities, failures and completion. Avoid fake percentages or speeds during same-volume rename. Measure updates with a bounded history.
- 2026-12-23T12:27Z Review tightened the check for a changed total at completion and verified the actual final write count before finalizing.
  - Files typecheck, all 12 focused tests and the whitespace check pass. A repeat measurement again peaked at 22 samples per copy.
- 2026-12-23T12:27Z Signed local commit 869ea83a5 on kit/t798-transfer-speed is ready for coordinator review. The worktree is clean.
  - Only the Files meter and its tests changed. T797 owns presentation, T800 the real filesystem operation, and T799 remains open for lifetime.
  - No push, CI, native build, app launch or installation.
- 2026-12-23T12:28Z Reviewed 869ea83a5 and the fixture checks. Requested Linux coverage in the next available joint run on kit/t798-transfer-speed-check. T797 will use this meter with generated observations in its design.
- 2026-12-23T12:42Z blocked: Reviewed the measurement code and all 12 local checks. Waiting for the shared Linux run on both architectures before landing. T814 exercises this meter independently.
- 2026-12-23T12:52Z Confirmed this change is in Kit workflow 51336207434 at 4e8b98695. Both Linux architectures requested. Check results by 13:19 UTC if still outstanding.
- 2026-12-23T13:17Z Read the ARM64 unit log from 51336207434. The generated copy reported 524,325 bytes and a measured rate before finalizing. The local rename reported no byte rate. Waiting for x86_64.
- 2026-12-23T13:19Z blocked: Arm64 passed. At the 13:19 UTC deadline the x86_64 build in 51336207434 was running after the ARM jobs. Asked Kit once for all three tasks. The real copy operation is separate in T800.
- 2026-12-23T13:40Z blocked: At 13:40 UTC the x86_64 behaviour-1 job in 51336207434 failed decoded-pixels.many.gone. The Files suite was still running. Asked Kit to handle the picture result. Keeping the meter off main pending a green joint run.
- 2026-12-23T13:45Z The two Linux Files logs from 51336207434 each show 131 passes and one configuration skip. Both recorded progress for 524,325 bytes before finalizing. Renaming the file had no byte rate. The x86_64 picture failure still holds the joint run.
- 2026-12-23T13:51Z blocked: Verified the new run 51347768497 on 496e61942 includes the meter unchanged from 869ea83a5. Check both architectures, including the failed picture case from the earlier run, by 14:48 UTC.
- 2026-12-23T13:56Z Kit combined the matching revisions in run 51348775704 at 5f027db1a. Verified the commits in that run. Check the two Linux results by 15:03 UTC. This replaces the separate deadlines.
- 2026-12-23T14:07Z Verified inclusion in Kit run 51351437019 at 7660310d6. Check both Linux results by 15:16 UTC. This replaces the earlier deadline for this work.
- 2026-12-23T14:33Z Read the arm64 Files unit log at 7660310d6. There were 229 passes, one skip and no failures. The x86_64 build follows the arm64 phase and is queued. Keep the original deadline.
- 2026-12-23T14:49Z blocked: Shared run 51351437019 at 7660310d6 supersedes the earlier runs. arm64 passed. The x86_64 build has passed and its six test jobs are running. Check the results by 15:16 UTC.
- 2026-12-23T14:57Z blocked: Run 51351437019 at 7660310d6 finished. Both Files suites passed 229 with one skip. Kit openFile returned noAnswer instead of canceled on x86_64 in job 158672834379. Waiting for a corrected joint check from Kit.
- 2026-12-23T15:03Z 201994363 on main has the meter and queue from 545d02e2b. I compared the files against 496e61942 and read both Linux logs from 51347768497. Each passed 163 Files checks and skipped one unrelated icon case. All 19 jobs that ran passed.
- 2026-12-23T15:03Z unblocked: The independent run covers these exact sources and has no T625 dependency.
- 2026-12-23T15:03Z done

## Result

Landed in 201994363. Each running copy contributes once to the combined speed. An idle copy loses its stale rate. An instant rename has no invented speed. T814 and T797 cover the native transfer and its windows.
