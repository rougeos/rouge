---
id: T2609
title: Settings and Software — Resume interrupted reads when the apps service restarts
status: done
owner: apps-coordinator
area: apps
created: 2026-12-29
updated: 2026-12-29T13:12Z
parent: T2574
---

## Goal

Image 27 can close a waiting call when a service restarts. Settings should recover the saved automatic updates choice. Software should recover a catalog read without asking the person to reopen it.

Check the actual delivery paths with Kit T2608. Repeat only reads. A change the person requested must never be sent twice. Keep the service’s last confirmed answer separate from an unknown result.

## Done when

- [x] Reproduce an interrupted automatic updates Watch and catalog read. Verify recovery after a pause, including a five-second interruption, without user input.
- [x] Cover cancellation, stale answers, explicit failures and no replay of writes. Check both architectures with Kit and report installed coverage separately.

## Log

- 2026-12-29T12:07Z started: Kit flagged two readers in T2608. Inspecting their actual call paths and failure reasons before changing them. Image 27 remains independent.
- 2026-12-29T12:08Z Settings stops observing when Watch closes. Kit reports an unanswered close as unknown/closed or, if the write to the socket failed, notSent/noConnection. A lost save opens one fresh Watch that can close the same way.
- 2026-12-29T12:09Z Software ships the browse session. Its shared Watch already reconnects. A separate List can still fail with a live Watch, and an interrupted Text or Art read ends without retry.
  - Kit reports the closed stream as interrupted/closed, or notSent/noConnection for a failed write. Retain the existing recheck for changed marks and leave the local parser, decoder and management calls alone.
- 2026-12-29T12:09Z Traced useMarket to List, Watch, Text and Art in the browsing package. A closed catalog Text currently becomes a missing catalog. Settings uses its automatic updates controller only in tests at this revision. No page activation or service grant is part of this change.
  - Prepared a clean dependency install and a baseline at 27464c6f47 for comparing the same tests before and after the repair.
- 2026-12-29T12:10Z Added controlled socket tests for a five-second restart, a second closure after a lost save, and a manual check or last unsubscribe during notification. The Apps coordinator will verify the original and changed code.
- 2026-12-29T12:11Z All 109 Settings and 264 Software tests passed at the starting revision. The new Settings tests fail there on both interruptions. The first closed Watch gets no new call, and losing the save reply plus its recovery Watch leaves the person without a reading.
- 2026-12-29T12:11Z Added Software regression cases for a closed List while Watch stays connected, superseded requests and canceled retries.
  - The catalog tests distinguish a lost Text or Art connection from an explicit refusal and verify that provisional bytes never reach the parser or decoder.
- 2026-12-29T12:11Z Software failed five checks on the original revision. A closed List never resumes even with Watch connected. Text and Art lost the distinction between a broken connection and a missing file. The socket tests cover both incomplete transfers.
- 2026-12-29T12:12Z Settings now retries only Watch after transient failures, including a save that never reached the socket. The delay doubles from one second to thirty, resetting after a reading.
  - A manual check or the last subscriber leaving cancels the timer. An explicit failure still waits for a check. Handed off the focused tests and controller to the Apps coordinator for verification.
- 2026-12-29T12:13Z Settings now passes all 113 tests, its type check and the app build. The same ten focused tests failed three times before the fix and all ten pass now. On the controlled clock a five-second restart succeeds at seven seconds. Both a lost save reply and an unsent save lead only to a new Watch.
- 2026-12-29T12:13Z Software now schedules only browse List and interrupted Text or Art again at 1, 3 and 7 seconds. That spans a five-second restart and stops if the socket stays absent. Watch still owns later reconnects.
  - Each pause releases its read slot. A changed source, closed page or reload cancels the old work. Explicit service refusals, permission reads and management calls stay outside the retry path.
- 2026-12-29T12:15Z Final focused Software cases go from 32 of 38 on the original to all 38. Resuming Text and Art keeps the original source and catalog marks. A permanently absent socket stops after three retries. Received failures stay final. The test clock now waits for the render, removing a new React warning.
- 2026-12-29T12:15Z checked: Reproduce an interrupted automatic updates Watch and catalog read. Verify recovery after a pause, including a five-second interruption, without user input.
- 2026-12-29T12:15Z Signed 41b9e6273 on kit/t2609-app-reads. Both app type checks, builds and all six component structure checks passed. All 113 Settings and 269 Software tests passed locally after waiting for the render. Starting Kit checks on both architectures.
- 2026-12-29T12:16Z Run 52518503631 started at 12:15 UTC. Kit agreed to an independent Apps landing after the green run. Desktop 72 will pick it up from main. T2570 changes only a comment under apps.
- 2026-12-29T12:16Z blocked: Waiting for run 52518503631 on 41b9e62735. Read the unit and screen jobs on arm64 and x86_64 before landing. Check the run by 12:32 UTC.
- 2026-12-29T12:23Z After 7 minutes 40 seconds on the short path the screen jobs have passed on arm64 (4m08s) and x86_64 (5m30s). Both unit jobs are still running. The other skips are the full-build jobs outside this path.
- 2026-12-29T12:24Z unblocked: Kit short run 52518503631 passed on 41b9e62735. Both Apps unit jobs passed in 7m44s and 7m50s, alongside the two screen jobs. Checking the integration tree.
- 2026-12-29T12:25Z Landed independent Apps change 042d55e640 on main. Verified all eight files match the signed and tested branch. The four job logs include the retry and lost-write tests on both architectures and 126 clean-install entries on each. No failed or unjudged screen checks.
  - Installed checks remain on T508 for signed Software and T852 for the Settings page. Watching the full main run.
- 2026-12-29T12:25Z checked: Cover cancellation, stale answers, explicit failures and no replay of writes. Check both architectures with Kit and report installed coverage separately.
- 2026-12-29T12:26Z blocked: Waiting for the full main run 52520131188 on 042d55e640 after the Apps landing. All four required short-path jobs passed. Follow up by 12:54 UTC.
- 2026-12-29T12:33Z Eight minutes into main run 52520131188, the arm64 build and first unit job, both compositor builds and the debug check are green. The x86_64 build and the remaining jobs are still running or queued.
- 2026-12-29T12:44Z unblocked: The x86_64 conformance job on main failed. Inspecting the timing and checking ownership with Kit.
- 2026-12-29T12:44Z Main run 52520131188, job 162491914877 reports a single late canvas switch. HowAComponentIsWritten took 6.48 frames on round 1. Of 130 switches the median was 1.92 frames, with no missing entries. Both clean-install checks on the branch passed. Keep the original verdict until a rerun is read.
- 2026-12-29T12:44Z Kit T2600 tracks the canvas measurement. The six-frame budget applies to this example and the median limit is two. Kit confirmed Apps will rerun the failed job once the run ends and report if the same example fails again. No Kit paths changed here.
- 2026-12-29T12:44Z blocked: Waiting for the remaining jobs in main run 52520131188 to finish before repeating its failed job. Kit is tracking the timing check under T2600.
- 2026-12-29T12:50Z The main arm64 conformance job finished but its canvas switch time was unjudged. The runner measured 1.54 times the reference. The median was 2.105 frames and the maximum 5.93. No individual switch was late. T2600 tracks this separately from the application checks.
- 2026-12-29T12:54Z After 28m30s, 36 jobs have passed, only x86_64 behavior group 7 remains and the canvas timing is the sole failure. Checked with Kit on the rerun queue. Image 27 uses desktop 71, before this change.
- 2026-12-29T12:56Z Full run 52520131188 finished with 37 jobs passing and one failure, the nonblocking x86_64 canvas measurement. The workflow reports success. The next full run 52522842980 has started and includes 042d55e640. Verified Kit, Apps and the workflow are byte-identical between the two commits.
  - Kit asked us to use that run for the repeat measurement because adding another run can cancel a queued landing. No manual rerun was started.
- 2026-12-29T12:56Z blocked: Check the x86_64 canvas switch measurement from 52522842980 with Kit T2600. The app checks on both architectures passed. The installed checks remain in T508 and T852.
- 2026-12-29T13:11Z unblocked: In run 52522842980, x86_64 job 162507409078 passed all 130 canvas switches on the same Kit and Apps code. The median was 1.73 frames, the maximum 4.81 and no entry was late. No changes to the test or its limit.
- 2026-12-29T13:11Z The arm64 timing in 52522842980 was unjudged again on a slow runner. Sent both measurements to Kit T2600. The direct app checks passed on both processors. The desktop 72 candidate at 98b52d0e38 retains all eight landed files.
- 2026-12-29T13:12Z done

## Result

On main at 042d55e640. After a five-second interruption, Settings and Software recovered at seven seconds in the controlled tests. Closing the page cancels the retry. A save or install is never repeated.

All 113 Settings and 269 Software tests passed locally. The unit and screen jobs passed on arm64 and x86_64 in 52518503631. The separate canvas timing issue is with Kit in T2600.

T508 still needs the installed Software package and service grant. The automatic updates controller needs its Settings page and installed check in T852. T2618 covers the separate App Permissions page.
