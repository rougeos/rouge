---
id: T911
title: Files — Prevent impossible speeds on the first copy update
status: done
owner: Files transfer agent
area: apps
created: 2026-12-23
updated: 2026-12-23T18:50Z
parent: T814
---

## Goal

The Kit reporter can deliver zero and the current byte count in the same poll. A generated 16 MiB first poll at 100 ms showed 800,000 MiB/s in Files. The combined view inherited it. The time between callbacks cannot measure the time spent copying.

Use a measured interval. Keep unknown speed distinct from a real stall. Leave discovery, queue delays, renaming and finalization out of active copy speed.

## Done when

- [x] Show the old behavior and verify a realistic first poll, slow preparation, a delayed poll, two simultaneous jobs and late updates after cancellation. Preserve individual and combined speed, progress and finalization.
- [x] Review the change with Kit, verify the two Linux targets and land the corrected meter or producer.

## Log

- 2026-12-23T16:21Z started
- 2026-12-23T16:22Z Reproduced a first-poll spike in T814 with real timers and controlled counters. Testing the producer at the first Kit poll, including a separate zero count, two simultaneous jobs and a final read that comes just after the initial one. Comparing a one-second warmup against the existing two-second window.
- 2026-12-23T16:23Z Compared 100, 500 and 1,000 ms minimum intervals in isolated replays. Replacing a synthetic first zero with the count in its first 100 ms and requiring actual samples a second apart suppressed a 3 ms final-read spike. A delayed 16 MiB over four seconds still gave 4 MiB/s. Snapshots alone cannot establish a rate.
  - A one-second threshold changes five half-second examples. The same-timestamp test also counts unmeasured bytes, and a generated 512 KiB stream finishes too quickly to guarantee a positive measurement on a real clock.
- 2026-12-23T16:26Z Proposed Files change keeps the two-second window. An initial positive count within 100 ms of zero becomes the baseline. Rates need two readings at least one second apart. A short copy can finish without a rate.
  - The new Kit wrapper test first failed at 16,000 MiB/s. With the change, the normal timer and a final read just 3 ms later gave no rate. Idle reached zero, 48 + 16 MiB/s combined to 64 once, and cancellation, retry and invalid samples passed.
  - The focused tests passed 56 with 13 skips for Linux directory pins. Strict Files type checking and git diff --check passed. Sent the local patch for review. Hosted verification is outstanding.
- 2026-12-23T16:26Z Signed local 6347986a2 on kit/t911-files-speed from 1fb2b3752 after review. Only the Files meter and its three focused test files changed. The worktree is clean. No push or hosted job. Kit integration and both Linux targets remain with the coordinator.
- 2026-12-23T16:26Z checked: Show the old behavior and verify a realistic first poll, slow preparation, a delayed poll, two simultaneous jobs and late updates after cancellation. Preserve individual and combined speed, progress and finalization.
- 2026-12-23T16:26Z blocked: Awaiting the coordinator’s joint Kit run and Linux results on both targets for 6347986a2.
- 2026-12-23T16:26Z The signed tree matches the reviewed change. Sent it to Kit for review and inclusion in the next joint Linux run.
- 2026-12-23T16:30Z Kit reviewed the meter against T847. The reporter may still pause for more than two seconds on a slow disk. Kit will consider shorter writeback steps after measuring. Started gh-51382196707 on arm64 against matching modules to exercise all transfer tests, including the Linux position checks.
- 2026-12-23T16:32Z Verified arm64 gh-51382196707 at 6347986a2 using the matching native modules from 51375569159. All 69 tests passed, including the 13 cases that hold real Linux directory handles. No skips. This is a targeted trial. Kit accepted the change for the next combined run.
- 2026-12-23T17:08Z blocked: Verified that the reviewed patch is in Kit run 51389935984 on kit/joint-j4 at 6aef276f4. Waiting for both Linux targets by 18:07 UTC.
- 2026-12-23T17:10Z blocked: Kit 51389935984 at 6aef276f4 stopped before Apps tests. The arm64 renderer build was missing material_filled. Notified Kit and requested new checks on both Linux targets.
- 2026-12-23T17:16Z blocked: Kit corrected both renderer initializers and started 51391698860 on c52558028. Confirmed no Apps files changed. Check both Linux results by 18:21 UTC.
- 2026-12-23T17:44Z blocked: Run 51391698860 on c52558028 passed Apps on arm64. Kit’s first-size check could not find the compositor. x86_64 was skipped. Kit has the failure and the request for the next run.
- 2026-12-23T17:44Z Read the actual unit log. Short samples, missing time and non-increasing counters passed. Files passed 282 with one absent-helper case skipped.
- 2026-12-23T17:45Z blocked: J5 51395703930 on e9e1406d4 moves the first-size check to the shard with a compositor. No Apps files changed. Waiting for both Linux targets by 18:40 UTC.
- 2026-12-23T17:47Z blocked: Corrected scope from Kit. J5 51395703930 checks arm64 and macOS. Confirmed the same patch in K2 51398035679 at d6579deaa for x86_64. Checking both by 18:52 UTC.
- 2026-12-23T18:04Z Verified 3cacf21a9 on main has the reviewed speed fix. Kit T847 at f8ba2233b now measures bytes that reached the disk on supported Linux volumes. The first full second matters because Kit saw 1.6 seconds between some updates on a slow disk.
  - The macOS and container paths still count writes. Keep the final wait separate. T914 will supply actual slow volume timing for replay.
- 2026-12-23T18:04Z blocked: Landed in 171946f81. Checking arm64 run 51395703930 and x86_64 run 51398035679 before closure, by 18:52 UTC.
- 2026-12-23T18:14Z Read arm64 job 158816070024 in run 51398035679 on d6579deaa. The first poll delivered zero and the new count together without creating an impossible speed.
  - Store passed 18 tests and Files passed 327. The check for a missing image helper skipped because the helper was present. The x86_64 result is outstanding.
- 2026-12-23T18:20Z Kit supplied six actual callback sequences in message 7684 from run 51399789469. T962 is checking the speed meter with the previous and proposed write sizes. The slow disks were rate-limited test devices.
- 2026-12-23T18:32Z J5 run 51395703930 at e9e1406d4 did run both Linux targets. Read jobs 158804605974 and 158824952367. Each passed 282 Files and 12 Store checks. The Files missing-helper case skipped with its helper installed.
  - The run failed. Four x86_64 system helper checks failed in the area of T937. Two macOS Kit picture cases timed out. Told Kit and kept K2 verification separate.
- 2026-12-23T18:50Z checked: Review the change with Kit, verify the two Linux targets and land the corrected meter or producer.
- 2026-12-23T18:50Z Read x86_64 job 158838993452 and arm64 job 158816070024 from 51398035679. Each passed 386 Apps checks with two missing-helper cases skipped. Five separate Kit system checks failed on x86_64 and are tracked in T937.
  - The entire apps tree matches main. Kit landed the changes before we received both results. Asked Kit to preserve the order in future joint runs.
- 2026-12-23T18:50Z done

## Result

Landed at 3cacf21a9. Both Linux runs confirmed that the first update alone cannot produce a speed. Slow-device sequences are covered in T962.
