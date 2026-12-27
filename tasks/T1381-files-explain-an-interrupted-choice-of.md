---
id: T1381
title: Files — Explain an interrupted choice of transfer destination
status: done
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T12:37Z
parent: T1376
---

## Goal

T1376 found a new listing can silently end a pending Copy To or Move To choice in the same folder. Have the controller report the existing stale listing outcome for a changed listing during that choice. Preserve explicit cancellation, genuine navigation, and all safety checks.

Keep the interface and the transfer queue unchanged. A fresh press can start a new choice.

## Done when

- [x] Cover a new entry, unrelated image edit, same-name replacement, actual cancel and navigation away and back. Check both Copy To and Move To, resize, a delayed answer, a new press and a job already running.
- [x] Review the change against T1376 and run the relevant checks on both Linux architectures before landing. No automatic retry or new design.

## Log

- 2026-12-24T10:04Z started
- 2026-12-24T10:06Z The current hook discards every result when a listing changes. I will separate the browser visit from the displayed listing and exercise late delivery on both sides of queue admission before altering the hook.
- 2026-12-24T10:07Z Four checks reproduced the missing outcome on 63d4df3ed. New arrivals, a changed JPEG during Copy To and Move To, and a disappearance after confirmation all left the status empty. Explicit cancellation, close and an immediate fresh choice still worked.
- 2026-12-24T10:11Z The first full comparison kept admissions and filesystem outcomes unchanged in all 156 trials. Fifty-four interrupted requests now report staleListing. Four transfers already admitted finished successfully. I added a delayed receipt check and a separate explicit Cancel followed by refresh.
- 2026-12-24T10:13Z checked: Cover a new entry, unrelated image edit, same-name replacement, actual cancel and navigation away and back. Check both Copy To and Move To, resize, a delayed answer, a new press and a job already running.
- 2026-12-24T10:13Z The two-file patch at 63d4df3ed is ready. Run bash build/t1381/verify review. Four failures on the original controller, then 208 passing checks, 52 skips, Files types and controller structure passed.
  - The replay covered path and selection away and back, a new choice before an old reply, explicit cancel, and a delayed receipt after queue admission. All 40 replacements stayed out of the queue. No UI or Kit change.
  - Patch SHA-256 0562a49b407253d868f80b41226d5c1d9d18fceba0904b7f945ec7534eb1427a. Native Linux checks are outstanding.
- 2026-12-24T10:13Z blocked: Awaiting Apps review and both hosted Linux results.
- 2026-12-24T10:14Z The combined trial spent 145 seconds waiting for one of three Linux build slots and timed out before the suite began. Queued the final patch with a longer deadline. Keeping this separate from a test failure.
- 2026-12-24T10:15Z Replayed the final two-file correction against 63d4df3ed. All four missing outcomes failed on the old source. The revision passed 208 applicable tests with 52 platform skips plus type and controller checks.
  - The separate 156-case run found 54 changed final statuses and no changed admissions or file results. All 40 same-name substitutions were refused and the four accepted jobs finished once. These used macOS watches and controlled transfer replies.
- 2026-12-24T10:15Z blocked: The approved controller patch awaits the joint local Linux trial, both hosted targets and comparison with main. No visual wiring yet.
- 2026-12-24T10:19Z Signed dd17795b1 on 1bd7fb761 and gave it to Kit after checking the tested Files tree. The local Linux arm64 run started after 171 seconds in the queue. With T1375 it passed 670 checks with one skip plus 23 app removal checks. The 18 first window identities and 20 Open results stayed correct.
- 2026-12-24T10:19Z blocked: Waiting for the next joint build after 1bd7fb761, both hosted Linux targets and comparison with main. The design remains with T797.
- 2026-12-24T12:21Z blocked: T1388 passed both Linux targets. The same app changes passed arm64 on the current framework. Awaiting x86_64 and comparison on main in T1426.
- 2026-12-24T12:37Z unblocked
- 2026-12-24T12:37Z Verified dd17795b1 in the combined change 9c03aea91. Run 51579990825 passed on both Linux targets. I checked the cases and compared the entire Apps tree on main at 6f1f9640f with that build. T1426 records the jobs.
- 2026-12-24T12:37Z checked: Review the change against T1376 and run the relevant checks on both Linux architectures before landing. No automatic retry or new design.
- 2026-12-24T12:37Z done

## Result

A destination choice interrupted by a folder change is distinct from Cancel. Files does not automatically retry the transfer. Landed in 6f1f9640f.
