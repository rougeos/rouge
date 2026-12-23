---
id: T962
title: Files — Replay copy speeds measured on slow disks
status: done
owner: Files transfer agent
area: apps
created: 2026-12-23
updated: 2026-12-23T19:35Z
parent: T911
---

## Goal

Use the observations from Kit T914 in the Files speed meter and shared transfer queue. A 24 MiB copy on the earlier implementation could go five seconds between reports. The proposed change reduces the time between reports on a slow volume.

Check the rates someone would see while copying, including the first update, two simultaneous copies, a stall and finalization. Keep the measurements separate from expectations about real devices.

## Done when

- [x] Replay the original and revised 5 MB/s and revised 20 MB/s readings from Kit. Report the time until the first rate, the range of observed rates, any false stall and what happens at the last write.
- [x] Keep a small deterministic regression test for the measured behavior, including a clock tick between updates and concurrent copies. Check the production queue and speed meter. No simulated throughput belongs in production.
- [x] Review the results with Kit. Verify both Linux targets before landing any test change.

## Log

- 2026-12-23T18:20Z started
- 2026-12-23T18:20Z Read the six T914 series and T911 behavior. Kit’s JS reporter in bec22272c matches the measured Kit revision. Replaying via its controlled native counter, actual 100 ms reporter, Files queue and an independent Files meter. The supplied counts are MiB, while the device limits are decimal MB/s.
- 2026-12-23T18:21Z The old 5 MB/s stick trace reported zero in 31 consecutive 100 ms frame reads, from 2100 through 5100 ms. Its only positive reading came at the last count immediately before finalizing. No revised trace produced a false zero. First revised rates appeared at 1100 or 1200 ms.
  - The actual Kit reporter delivered zero and 2 MiB at 100 ms in the revised ext4 20 MB/s trace. The first measurement used only the 22 MiB that followed over 1100 ms. The independent meter and queue agreed at every frame.
- 2026-12-23T18:22Z Eight deterministic traces produced 403 frame records and replayed identically. Revised positive frame ranges in decimal MB/s were 3.81–4.98 and 4.46–5.72 at 5, then 15.73–19.92 and 16.48–22.37 at 20 for stick queue and ext4. A modeled pause reached zero exactly two seconds after the last count. Two jobs first showed 24.78 MB/s at 1200 ms. Finalizing removed the finished writer from the total.
  - The proposal adds one deterministic queue test only. Files types passed. Queue, progress and producer suites passed 60 on macOS with 31 skips and 87 on Linux arm64 with four native module skips. The native counter and finalization timing were simulated. The 100 ms Kit reporter, queue and meter were real.
- 2026-12-23T18:22Z checked: Replay the original and revised 5 MB/s and revised 20 MB/s readings from Kit. Report the time until the first rate, the range of observed rates, any false stall and what happens at the last write.
- 2026-12-23T18:22Z checked: Keep a small deterministic regression test for the measured behavior, including a clock tick between updates and concurrent copies. Check the production queue and speed meter. No simulated throughput belongs in production.
- 2026-12-23T18:22Z blocked: Unsigned test ready for Apps review. Kit review and both native Linux targets remain open.
- 2026-12-23T18:22Z Signed 34780bb3ecd95a19f4bca04123357584d30aeeea on kit/t962-files-meter. The test-only diff matched the approved patch byte for byte before and after commit. No push or workflow. Both native Linux checks still required.
- 2026-12-23T18:22Z The queue and meter agreed for all 403 observations. The revised traces first showed speed after 1.1 to 1.2 seconds and correctly showed zero during the injected pause. Sent the measurements to Kit. Compared the signed one-file test in 34780bb3e with the reviewed change and sent it for the joint run.
- 2026-12-23T18:22Z blocked: Waiting for Kit to include the regression test after T955 and check both Linux targets.
- 2026-12-23T18:33Z Verified the replay patch in Kit’s joint branch at 265994482. The original reviewed change is 34780bb3e.
- 2026-12-23T18:40Z Confirmed the reviewed change in Kit run 51407557066 on kit/joint-c2 at 3703f545c. The run began at 18:31 UTC. Check both Linux targets before closing.
- 2026-12-23T18:40Z blocked: Waiting for the results of Kit run 51407557066 and the landing. Check by 19:31 UTC.
- 2026-12-23T19:02Z Read the arm64 unit log of 51407557066 on 3703f545c. Files passed 368 checks. The missing-helper case skipped because the helper was available. The x86_64 build has started.
- 2026-12-23T19:33Z unblocked
- 2026-12-23T19:33Z Read both unit logs from 51407557066 at 3703f545c. On each Linux target Files passed 368 checks and skipped the one for a missing picture helper. All five app suites passed 427 checks per target. Sent Kit the approval to land. Compare the Files tree on main before closing.
- 2026-12-23T19:33Z checked: Review the results with Kit. Verify both Linux targets before landing any test change.
- 2026-12-23T19:33Z blocked: Waiting for Kit to land the approved joint tree on main.
- 2026-12-23T19:35Z unblocked
- 2026-12-23T19:35Z done

## Result

The speed checks replay slow disk updates and the wait for the last write. The tests cover individual and combined rates.

Landed in 7389a3212. The Files tree at 4412a5210 matches run 51407557066 on both Linux targets.
