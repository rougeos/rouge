---
id: T1293
title: Settings — Recheck a default if a file type alias finds a different viewer
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T08:15Z
parent: T645
---

## Goal

Settings can already have a row for a file type when another app asks about the same type by another name. T1291 found that a newer lookup can supply a different viewer while Settings immediately returns to the older row.

Reconcile this discrepancy in the existing controller without making a preference change. Keep the current design, user selection, query and public APIs. Kit T1290 separately covers a change after the last reading.

## Done when

- [x] Retire the stale choice before it can be pressed. Keep the selected type and the full list consistent after the new reading or a failed refresh. Cover changed, missing and unchanged viewers, filtering, a change of page and an overlapping save. No loop or automatic preference writes.
- [x] Verify the current controller against the original failure and the previous Settings cases with generated replies. Hand off the reviewed change for the shared Kit checks on both Linux targets before landing.

## Log

- 2026-12-24T06:52Z started
- 2026-12-24T06:53Z Comparing an alias lookup against the complete canonical row, including viewers, names and the effective default. A mismatch should hide the offer until one new list arrives. The tests will use a hidden selection and a held writer, without changing the visible design.
- 2026-12-24T06:54Z Four focused cases failed before the fix. A viewer replacement with the same ID, a change of default source, a missing viewer and a refresh during a save all left the old list in place.
  - With the controller change, all 38 Settings checks passed, including the 21 invitation and writer cases. Strict types, controller structure and whitespace passed. Rechecking the original PNG trace separately.
- 2026-12-24T06:55Z The original PNG trace now retires the earlier offer, issues one full list read and presents PairSystem before a fresh explicit save. No preference call occurred during reconciliation. In a separate trace, a PDF selection in the same turn as a delayed alias answer stayed on PDF without another read.
  - The two-file candidate on kit/t1293-settings-alias is ready for coordinator review. Run bash build/t1293/replay and bash build/t1293/replay png. The 38 local tests passed. Shared Linux checks remain with the coordinator and T1290 still covers changes after the last reading.
- 2026-12-24T06:55Z checked: Retire the stale choice before it can be pressed. Keep the selected type and the full list consistent after the new reading or a failed refresh. Cover changed, missing and unchanged viewers, filtering, a change of page and an overlapping save. No loop or automatic preference writes.
- 2026-12-24T06:56Z Reviewed and signed 85c443638. Matched the patch and verified its signature. Reran the 38 Settings tests, types, controller structure and PNG trace. The old name disappeared before another press and a PDF selection made while waiting was preserved.
  - Kit has the change for a shared Linux run. A replacement after the latest read still needs T1290.
- 2026-12-24T06:56Z blocked: Awaiting both Linux results and landing with Kit.
- 2026-12-24T07:00Z Kit included the change as 652c5b255 for the next shared run. Both changed files and the patch match the reviewed commit. Kit also reports all 38 tests passed. Both hosted results are still pending.
- 2026-12-24T08:14Z I checked the reviewed code against 39eec92f5 and the landing at 6dd6c9db3. Run 51534947132 passed 656 app tests and 65 Files window checks on each Linux target. Two decoder-absence cases skipped on each.
  - Kit merged after arm64 passed. The x86_64 result came after the merge. I verified it before closing this task. T1246 records the job details.
- 2026-12-24T08:15Z checked: Verify the current controller against the original failure and the previous Settings cases with generated replies. Hand off the reviewed change for the shared Kit checks on both Linux targets before landing.
- 2026-12-24T08:15Z done

## Result

Settings retires the previous viewer choice when its record changes. A failed refresh cannot authorize a save.
