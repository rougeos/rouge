---
id: T930
title: Files — Queue a whole copy selection before starting the first file
status: done
owner: Files transfer agent
area: apps
created: 2026-12-23
updated: 2026-12-23T18:50Z
parent: T797
---

## Goal

One copy can publish its result before Files has checked the rest of a selection. That changes the destination listing and can prevent the other files from entering the queue.

Check the ordered rows together, then submit one job per file before the first dispatch. Respect an explicit cancellation during preparation.

This covers regular files in existing folders. Once work starts, each job can succeed, fail, be canceled or require a choice independently. Leave moves and the storage of interrupted work unchanged.

## Done when

- [x] Reproduce the T927 race with delayed replies. Prepare one ordered selection against both displayed folders before scheduling. Never silently discard an entry or submit a partial group when a check fails.
- [x] Keep two active slots, per-file conflicts, cancellation and original source and parent checks at dispatch. Verify byte names, repeated rows, destination changes during preparation, current Quit behavior and a listener reading a snapshot.
- [ ] Measure preparation with 1, 16 and 256 regular files. Check the actual Files producer in generated folders on both Linux targets and review before landing. Keep visual interaction with T797.

## Log

- 2026-12-23T17:09Z started
- 2026-12-23T17:09Z Base 6aef276f4 includes T911 and T917. Reusing the single transfer preparation for an ordered set of selected copy rows.
  - The queue will stage every validated job before publishing work, starting producers or notifying observers. Move continues to accept one item.
- 2026-12-23T17:10Z The Files type check passed. Single and multi-item transfers share one identity preparation, with one copy-only entry point for multiple rows.
  - The queue schedules once after staging. Testing delayed reads and the first observer with the existing controlled queue and producer fixtures.
- 2026-12-23T17:12Z Linux arm64 controlled pass on the pending change. 110 focused tests passed and 8 were skipped without the native Kit module, including the new mixed byte-name and conflict copy.
  - In 11 measured repetitions, fast 1, 16 and 256-file selections admitted every job in median 1.29, 1.10 and 2.46 ms. Held 256 took 3.81 ms.
  - Two preparation identity calls and four pins per selection. The 256 jobs produced 257 queue notifications. The delayed single-item control again admitted 2 and rejected 254 as stale.
- 2026-12-23T17:13Z macOS passed 79 focused checks, with 39 Linux or native skips. TypeScript and whitespace checks passed. Sent the unsigned four-file patch and replay to the Apps coordinator for review.
- 2026-12-23T17:13Z checked: Reproduce the T927 race with delayed replies. Prepare one ordered selection against both displayed folders before scheduling. Never silently discard an entry or submit a partial group when a check fails.
- 2026-12-23T17:13Z checked: Keep two active slots, per-file conflicts, cancellation and original source and parent checks at dispatch. Verify byte names, repeated rows, destination changes during preparation, current Quit behavior and a listener reading a snapshot.
- 2026-12-23T17:13Z blocked: Waiting for Apps review of the unsigned patch and both Linux native checks on the shared Kit build.
- 2026-12-23T17:15Z unblocked: Apps approved the four-file patch for signing. Keep the complete selection check in FolderCache and per-job validation in the queue.
- 2026-12-23T17:15Z Signed 6df8657465f9a95fa8d0826b0ea710b512ef4c67 locally on kit/t930-files-copy-selection with [skip ci]. The committed four-file diff matches the reviewed patch byte for byte.
  - The worktree is clean. No push or workflow.
- 2026-12-23T17:15Z blocked: Pending native Files producer verification on both Linux targets, arm64 and x86_64.
- 2026-12-23T17:16Z Reviewed the four files. The selected entries are copied into an ordered set before any delayed request. The producer gets a private copy of each identity. The first queue notification sees every job and can cancel the third while two run.
  - Verified the signed patch 6df865746 matches the reviewed diff and sent it to Kit for the next shared run.
- 2026-12-23T17:34Z Kit confirmed the selection changes for copies and moves in T930 and T932 for the shared build after T911 and T917.
- 2026-12-23T17:47Z blocked: Verified the reviewed patch in Kit run 51398035679 at d6579deaa. Waiting for arm64 and x86_64 results by 18:52 UTC.
- 2026-12-23T18:14Z Read arm64 job 158816070024 in run 51398035679 on d6579deaa. The full selection entered the queue before the first copy could change the folder.
  - Store passed 18 tests and Files passed 327. The check for a missing image helper skipped because the helper was present. The x86_64 result is outstanding.
- 2026-12-23T18:32Z Kit landed 072b2e439. Compared every file in apps/ at ccb7327f2 on main against d6579deaa from run 51398035679. The trees match. Still checking x86_64.
- 2026-12-23T18:50Z Read x86_64 job 158838993452 and arm64 job 158816070024 from 51398035679. Each passed 386 Apps checks with two missing-helper cases skipped. Five separate Kit system checks failed on x86_64 and are tracked in T937.
  - The entire apps tree matches main. Kit landed the changes before we received both results. Asked Kit to preserve the order in future joint runs.
- 2026-12-23T18:50Z done

## Result

Files queues the entire selection before the first copy starts. Landed at 072b2e439. The measured median for 256 entries was 2.46 ms to queue them. T797 covers the visible progress.

Both Linux app suites passed. The timing item remains unchecked because verification finished after landing.
