---
id: T2245
title: Onboarding — Identify unnamed disks in the installer warning
status: done
owner: apps-disk-warning
area: apps
created: 2026-12-27
updated: 2026-12-27T23:36Z
parent: T497
---

## Goal

OS T2185 now supplies a disk identifier with each Windows warning. Repeat T2242 against dc347a933 using the two new simulated disks. Confirm that only the affected rows are presented even with a stale or reordered list.

Use generated data and the installer stand-in only. Leave the preview and operating system untouched.

## Done when

- [x] Exercise both unnamed drives and only the second with the stand-in. Check all three warning codes. Identify rows solely by Disk.id, even when the order changes. Keep journal text out of the modeled screen.
- [x] Exercise one refresh that resolves a missing row and one that requires a new plan. Repeat the confirmation and changed-disk cases. Show which results come from modeled list changes. Leave a reproducible trial.

## Log

- 2026-12-27T23:32Z started
- 2026-12-27T23:33Z The contract names the affected row using a decimal disk ID in every Windows warning. The stock unnamed disks are 15 and 16. Both use the unknown warning when affected. I will also check the other codes and a stale list with changed IDs.
- 2026-12-27T23:34Z The private comparison now has 14 cases. I added generated changes that replace disk 16 before Plan and again before the next Probe. The candidate withholds incomplete warnings and retires consent on a new plan.
- 2026-12-27T23:35Z The stand-in returned only 15 and 16 with both affected and only 16 with the second affected when the third drive was paused. All three warning codes carried string disk IDs. Reversing the two lists independently and changing all warning text preserved the right rows in 56 modeled projections.
- 2026-12-27T23:35Z checked: Exercise both unnamed drives and only the second with the stand-in. Check all three warning codes. Identify rows solely by Disk.id, even when the order changes. Keep journal text out of the modeled screen.
- 2026-12-27T23:35Z One fresh list found disk 26 and kept the plan. After another simulated replacement the list held 36 instead of 26. A new plan named 36 and the stand-in rejected the old plan. Both Start refusals required a fresh review. A later change arrived through Watch after a dropped Start reply.
- 2026-12-27T23:36Z I repeated all 14 cases on dc347a933. My trace matched the original. The warning list followed IDs across all 56 modeled changes of order or text. A first refresh found the replacement drive. A second replacement required a new plan. I sent OS the result.
  - The simulator produced the service replies. The disk changes, screen mapping and confirmations were generated. No real disks or installer windows were used.
- 2026-12-27T23:36Z Two runs matched across 14 generated cases. Eleven simulated runs completed and one failed before writing. The late Watch matched all 12. The remaining Start calls were deliberate negative requests and changed-disk refusals. The preview and real hardware were untouched.
- 2026-12-27T23:36Z checked: Exercise one refresh that resolves a missing row and one that requires a new plan. Repeat the confirmation and changed-disk cases. Show which results come from modeled list changes. Leave a reproducible trial.
- 2026-12-27T23:36Z I repeated the final comparison with the additional attempt to use the old plan after a second replacement. Both obsolete plans were rejected. The 25 requests included 11 intentional negative checks, two refusals on changed disks and 12 accepted runs. Both recorded traces matched.
- 2026-12-27T23:36Z done

## Result

The installer handoff landed in 7cd83b3c0. I reproduced all 14 simulator cases. Each warning identified the right row across 56 modeled changes to order or text. One refresh recovered a missing ID. A second replacement needed a new plan and fresh confirmation. The real installer screens still need review.
