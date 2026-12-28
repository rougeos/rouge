---
id: T1789
title: Store — Refresh Updates when one app finishes on its own
status: done
owner: Store integration agent
area: apps
created: 2026-12-26
updated: 2026-12-26T22:06Z
parent: T1786
---

## Goal

In T1786 two detail pages saw the installed build change. Updates still showed the old build and offered the same update again. The OS can start a single update after the app closes, without a new Update All group.

Refresh local inventory after an individual update finishes. Keep the existing behavior for groups and reconnects. The action receipts, catalog schema and visual design stay unchanged.

## Done when

- [x] Reproduce a stale entry, then test automatic and manual completions, a repeated reply, a reconnect, and a group updating its parts. Avoid extra reads for every part. Keep current action ownership and cancellation rules.
- [x] Check the Store tests and types with a clean install, compare against the latest inventory reader, and review Linux results for both architectures before landing.

## Log

- 2026-12-26T20:59Z Kit accepted this change for build 33. The T1786 candidate applies to the Store reader in build 32. The installed observer for OS comes first in T1787.
- 2026-12-26T21:02Z On the Kit 32 candidate 97a052ea8 I independently reproduced the same three stale offers. Applying the T1786 candidate in a private archive passed all ten comparisons, strict types and 165 Store tests. The clean install and both Linux builds still need the final change.
- 2026-12-26T21:03Z started
- 2026-12-26T21:03Z Reproduced T1786 on d6e90832a after a clean offline install. Both details moved to the new build while Updates kept the old offer in all three cases (standalone automatic, opened during download and manual). The reviewed patch matches SHA-256 cc7c6108… and applies here. Kit 32 will be checked separately.
- 2026-12-26T21:05Z Placed the regression cases beside the Updates group controls, preserving the newer tests on Kit 32. Both clean offline installs passed strict types and structure, all 21 service checks and all 10 T1786 comparisons. Store passed 157 tests on d6e90832a and 169 against 97a052ea8. A group still gets one List at its end. The service exposes no parent for a job, so an overlapping standalone completion can wait for an unrelated group end or a reconnect.
- 2026-12-26T21:05Z checked: Reproduce a stale entry, then test automatic and manual completions, a repeated reply, a reconnect, and a group updating its parts. Avoid extra reads for every part. Keep current action ownership and cancellation rules.
- 2026-12-26T21:05Z Signed 12c334088 locally on kit/apps-t1789. Only useStoreUpdates.ts and appAccess.test.mjs changed. The final patch applies to Kit 32 without editing its inventory checks. Both Linux architectures and landing remain with the coordinator.
- 2026-12-26T21:06Z I reviewed the signed commit 12c334088 and all five added tests. The two changed files apply to the landed Kit 32 Store. My clean offline replay passed 169 Store tests, 21 service checks, ten comparisons, strict types and eight controller checks. Sent the commit to Kit for build 33.
- 2026-12-26T21:06Z blocked: Waiting for both Linux results in Kit 33 and the landing on main.
- 2026-12-26T21:07Z Kit reviewed the controller and five tests and accepted 12c334088 for build 33. It will run Store and the app service reader against the built module on both architectures.
- 2026-12-26T21:39Z I checked the two Store files at 2bf558da3 against 12c334088. The patch IDs match. I read the built-module reports for arm64 52011761894 and x86_64 52011771567. Both passed all 169 Store tests with none skipped. The system suite passed 140 and skipped one on each. Kit’s full runs and landing remain.
- 2026-12-26T21:39Z checked: Check the Store tests and types with a clean install, compare against the latest inventory reader, and review Linux results for both architectures before landing.
- 2026-12-26T21:39Z blocked: Waiting for Kit 33 to land on main after its full runs. Compare the two Store files with 2bf558da3 at landing.
- 2026-12-26T22:06Z unblocked: Kit 33 landed on main. Compared the full Store directory and both Linux reports.
- 2026-12-26T22:06Z The controller and five new tests landed in d03b844eb. Their file contents match 2bf558da3 and the full Kit 33 run on d202e576c. All 26 jobs in 52012638480 succeeded. I read 169 of 169 Store passes in each unit log, arm64 160820079767 and x86_64 160820217246.
  - The Store, Kit and desktop trees on main at eed399c41 match the full run. T1787 covers installed service observations separately.
- 2026-12-26T22:06Z done

## Result

Updates now rereads the installed builds after an individual app update finishes. A group still gets one refresh at the end. Both Linux targets passed all 169 Store cases.

The service does not identify a job’s parent. If an individual update finishes while an unrelated group runs, the refresh can wait until the group ends or the reader reconnects.
