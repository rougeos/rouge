---
id: T1462
title: Files — Keep the first transfer reading after a stall
status: done
owner: Files transfer agent
area: apps
created: 2026-12-24
updated: 2026-12-26T13:21Z
parent: T797
---

## Goal

T1461 reproduced a rate of 99 B/s after at least 1,000 bytes arrived in a two-second window. Two closely spaced reports discarded evidence of the restart. Keep that evidence when compacting samples.

## Done when

- [x] Cover the old failure at 99 ms and adjacent times in the same and neighboring sampling intervals. Preserve the startup baseline, idle decay, reporting limits, renames, cancellation, aggregate rate and bounded memory.
- [x] Check the landed meter and queue through the existing tests and the independent replay. Submit the minimal nonvisual patch for review and verify it on both Linux architectures before landing.

## Log

- 2026-12-24T13:11Z started
- 2026-12-24T13:12Z Using kit/t1462-files-speed from origin/main at 819a9d8d8. The queue, meter and reader are identical to T1461. I will run a new regression against that baseline first, then retain the first and last timed sample per interval and check the memory bound separately.
- 2026-12-24T13:14Z The new regression failed on 819a9d8d8. Keeping the first and last reading in each interval and merging duplicate timestamps gave 63 passes in the meter, queue and reader tests.
  - Across 10,000 controlled recoveries, 3,334 old rates fell outside the possible two-second byte range and zero revised rates did. The first sparse estimate was unchanged in every trial. A 200,000-report burst reached 43 retained samples, previously 22.
- 2026-12-24T13:15Z Independent replay from Apps review used 15,600 readings after three different stalls, including fractional times. Of those, 6,024 readings on main fell outside the possible byte range and none on the proposed patch. A separate 120,000-report burst kept 42 samples at most and held the steady rate.
- 2026-12-24T13:16Z Signed 3be00e0ce locally on kit/t1462-files-speed. The branch contains only the meter and focused regression. The patch matched the signed diff. Git has no configured SSH signer list here. Both signatures verified with ssh-keygen and the signer matched the parent.
  - Strict types passed on the meter, queue and reader. All six T1461 scenarios and 800 alignment cases replayed with the original inputs. The 99 ms rate was 500.09505 B/s. A cached view can still show the prior rate until a report or timer tick. No scheduling or preview change.
- 2026-12-24T13:16Z checked: Cover the old failure at 99 ms and adjacent times in the same and neighboring sampling intervals. Preserve the startup baseline, idle decay, reporting limits, renames, cancellation, aggregate rate and bounded memory.
- 2026-12-24T13:16Z Reviewed the signed patch 3be00e0ce and applied just those two files to the removal candidate 54f07c753. I verified both signatures and repeated the independent ledger. Sent 2c5582502 on kit/t1462-apps with both Linux targets explicitly selected.
- 2026-12-24T13:16Z blocked: Local tests, review patch and offline replay are ready. Awaiting the coordinator’s combined checks on Linux arm64 and x86_64 before landing.
- 2026-12-24T13:17Z blocked: Run 51592918330 on kit/t1462-apps at 2c5582502 requested both Linux architectures together. Check by 13:57 UTC. Compare the Apps tree after T1446.
- 2026-12-24T13:34Z The arm64 unit job 159464910109 on run 51592918330 passed all 867 applicable app checks, including the meter regression. T1471 measured a separate gap in what reaches the meter. T1474 asks Kit to investigate it.
- 2026-12-24T13:38Z Run 51592918330 passed on 2c5582502. I read the two unit and two Files window logs.
  - ARM jobs 159464910109 and 159464910294 and x86 jobs 159465094929 and 159465095125 each passed 867 app tests with two expected skips. All 131 additions passed, including the speed regression. All 65 Files cases agreed across architectures.
  - The remaining dependency is T1446, the preceding change.
- 2026-12-26T12:08Z blocked: Both original Linux results are in. Waiting for the combined check in T1624.
- 2026-12-26T13:21Z The reviewed meter and queue reached main in 0fbfabbdb after run 51946648963. Both targets passed the transfer cases, including the first reading after a stall. The landed Apps tree matches e9c5898f6.
- 2026-12-26T13:21Z checked: Check the landed meter and queue through the existing tests and the independent replay. Submit the minimal nonvisual patch for review and verify it on both Linux architectures before landing.
- 2026-12-26T13:21Z done

## Result

Landed in 0fbfabbdb. After a pause, the rate includes the first newly reported bytes. The shared sampler retains at most 43 readings.
