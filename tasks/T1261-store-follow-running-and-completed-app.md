---
id: T1261
title: Store — Follow running and completed app jobs through Kit
status: done
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T09:09Z
parent: T851
---

## Goal

Use the Kit T1254 app service in the Store controller layer for its first read-only view of real job types. Follow one stream across two readers and across pages. Keep failures and next-launch information attached to the right job.
Use generated or recorded replies through the shared methods. Leave the design, account, installed system and actual update operations alone.

## Done when

- [x] Exercise an empty first answer, manual and automatic work, an interrupted download restarting lower, missed intermediate steps, shared updates, a finished group with failed apps and a repeated removal without a source. Never infer group membership from timing.
- [x] Read the new snapshot after a disconnect, retain no obsolete callbacks or live subscriptions after close, and distinguish no jobs from unavailable information. Check Store types and tests with Kit T1254, then report what the command and page integration still needs.

## Log

- 2026-12-24T05:48Z started
- 2026-12-24T05:49Z Kit 58dc1475c exposes appsService.watch, AppJob and AppJobs. I am using a Store OwnSource with useSystemValue to share one read-only Watch until the last reader leaves.
  - The source must replace progress on each answer and discard values on disconnect. The app page will match known app identities without inferring group membership or a missing source. The shared inventory controller stays separate.
- 2026-12-24T05:51Z The first check against 58dc1475c passed strict Store types, controller structure and all 48 tests. Two mounted pages shared one Watch. A full replacement moved an automatic job from 82% to Waiting and a later 31% to 3% without an intermediate step.
  - A group completion and runtime stayed separate from two failed apps and a later successful job requiring restart. A repeated removal with no source remained available by app ID. Public job kinds pass through without translating group spelling in Store.
- 2026-12-24T05:51Z checked: Exercise an empty first answer, manual and automatic work, an interrupted download restarting lower, missed intermediate steps, shared updates, a finished group with failed apps and a repeated removal without a source. Never infer group membership from timing.
- 2026-12-24T05:52Z checked: Exercise an empty first answer, manual and automatic work, an interrupted download restarting lower, missed intermediate steps, shared updates, a finished group with failed apps and a repeated removal without a source. Never infer group membership from timing.
- 2026-12-24T05:52Z checked: Read the new snapshot after a disconnect, retain no obsolete callbacks or live subscriptions after close, and distinguish no jobs from unavailable information. Check Store types and tests with Kit T1254, then report what the command and page integration still needs.
- 2026-12-24T05:52Z A second 48-case pass included a separate generated Kit socket trial. Two readers observed 88%, Waiting, 2%, unknown on disconnect, then an empty new answer. Two Watch calls in sequence closed on the test disconnect and the last unsubscribe. Late callbacks and a pending reconnect were discarded.
  - Replay with bash build/t1261/replay. Install must use current job and page facts, then match the accepted job ID and reread local inventory. No active service or app command ran.
- 2026-12-24T05:52Z blocked: Waiting for Apps review of the isolated jobs controller and joint Kit verification.
- 2026-12-24T05:53Z Reviewed the controller, verified the exact tree and signed 84ce318b5 on top of 58dc1475c. Replayed Store types, structure and 48 tests. Two readers saw 88%, waiting, 2%, unknown and finally a fresh empty list. Both connections closed.
  - The public group kind is passed through. The raw fixture still uses the service spelling. All replies came from controlled inputs.
- 2026-12-24T05:53Z blocked: Waiting for Kit T1254 after OS T516, shared checks on both Linux targets and landing.
- 2026-12-24T08:52Z blocked: Landed on main in 0f79d047f. The arm64 checks passed. Waiting for the x86_64 half of 51544126181.
- 2026-12-24T09:09Z unblocked
- 2026-12-24T09:09Z Checked the change on main at 0f79d047f. The Apps tree matches 424c7cddf. Arm64 passed first and x86_64 verification finished after Kit landed the batch.
  - T1320 records the passing app and Files window checks on both targets. T1351 tracks the separate Kit name reader failure.
- 2026-12-24T09:09Z done

## Result

The Store shares one job subscription across its pages and checks again after reconnecting. Landed in 0f79d047f.
