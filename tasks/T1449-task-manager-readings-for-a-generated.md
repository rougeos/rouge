---
id: T1449
title: Task Manager readings for a generated app on arm64
status: done
owner: Task Manager reader agent
area: apps
created: 2026-12-24
updated: 2026-12-24T12:46Z
parent: T961
---

## Goal

Run the current read-only Task Manager controller with the installed Kit reader in a private arm64 test system. Use a generated test app seen in T1443 and the measurement method from T1249. The design and cross-account checks remain separate.

## Done when

- [x] Compare what is visible before start, while running and after exit with the matching counters. Distinguish memory from CPU and suppress any comparison without both observation boundaries. Report the first missing link if the interface is unavailable.
- [x] Keep raw names, counters and samples private. Use only the test account and generated app, no new grants, windows or changes to production files. Verify the guest has stopped.

## Log

- 2026-12-24T12:40Z started
- 2026-12-24T12:42Z The current Task Manager controller and Kit running reader match the source pin on the sealed TEST disk. Preparing a single isolated session and tracing read boundaries with the installed Node runtime. Adjacent controller messages alone do not prove consecutive polls.
  - The controller can be prepared under the Mac lock while T1447 goes first. Disk has 60 GiB free and pressure is normal. I will recheck before launch.
- 2026-12-24T12:43Z T1447 has stopped. The controller and reader bundle is ready. A local runtime pilot recorded filesystem events on a worker thread. The guest will separately sample the generated app’s counters and keep every reading private.
  - Free space is 59 GiB and pressure is normal. Both preflight checks require at least 40 GiB. Using one fresh clone and one bounded boot with the shared locks.
- 2026-12-24T12:44Z The one guest completed and its stopped state was independently confirmed. Both locks are released and 59 GiB is free. The generated app exited normally.
  - The public reader delivered ten callbacks, including initial absence, an unknown CPU baseline, known values and final absence. The independent trace saw fourteen worker polls. Comparing only the intervals with both boundaries and stable contributors.
- 2026-12-24T12:45Z All 7 published CPU rates with consecutive traced reads fell inside independent ranges. Their maximum width was 0.0565 core. Shifting the comparison by 0.1 core failed all seven. The first reading had no CPU baseline.
  - One silent active poll made two adjacent publications unsuitable as an interval. Using the actual preceding poll supplied both boundaries. All 8 memory readings agreed with equal neighboring gauges. The app was absent before launch and after exit.
  - The controller used the image’s pinned JavaScript source bundled privately on the installed runtime. No installed window, cross-account comparison or access change.
- 2026-12-24T12:46Z checked: Compare what is visible before start, while running and after exit with the matching counters. Distinguish memory from CPU and suppress any comparison without both observation boundaries. Report the first missing link if the interface is unavailable.
- 2026-12-24T12:46Z checked: Keep raw names, counters and samples private. Use only the test account and generated app, no new grants, windows or changes to production files. Verify the guest has stopped.
- 2026-12-24T12:46Z The aggregate replay and checksum review matched. Reproduce offline with python3 -B summarize.py inside build/t1449. README.md records the method and limitations. The last resolved controller value removed the row 260.2 ms after observed exit. All raw records remain private.
- 2026-12-24T12:46Z Verified the complete evidence manifest and independently reran the comparison. The 503 observations aligned with the reader. I checked the skipped interval between notifications and the deliberately shifted series. All seven shifted rates fell outside the allowed bounds.
- 2026-12-24T12:46Z done

## Result

The installed runtime on arm64 showed the generated app 607 ms after readiness and cleared it 260 ms after exit. All seven comparable CPU readings and eight memory readings agreed with the independent measurements. This exercised the controller without a window or a second account.
