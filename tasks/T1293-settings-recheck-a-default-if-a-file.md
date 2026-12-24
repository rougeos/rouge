---
id: T1293
title: Settings — Recheck a default if a file type alias finds a different viewer
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T06:54Z
parent: T645
---

## Goal

Settings can already have a row for a file type when another app asks about the same type by another name. T1291 found that a newer lookup can supply a different viewer while Settings immediately returns to the older row.

Reconcile this discrepancy in the existing controller without making a preference change. Keep the current design, user selection, query and public APIs. Kit T1290 separately covers a change after the last reading.

## Done when

- [ ] Retire the stale choice before it can be pressed. Keep the selected type and the full list consistent after the new reading or a failed refresh. Cover changed, missing and unchanged viewers, filtering, a change of page and an overlapping save. No loop or automatic preference writes.
- [ ] Verify the current controller against the original failure and the previous Settings cases with generated replies. Hand off the reviewed change for the shared Kit checks on both Linux targets before landing.

## Log

- 2026-12-24T06:52Z started
- 2026-12-24T06:53Z Comparing an alias lookup against the complete canonical row, including viewers, names and the effective default. A mismatch should hide the offer until one new list arrives. The tests will use a hidden selection and a held writer, without changing the visible design.
- 2026-12-24T06:54Z Four focused cases failed before the fix. A viewer replacement with the same ID, a change of default source, a missing viewer and a refresh during a save all left the old list in place.
  - With the controller change, all 38 Settings checks passed, including the 21 invitation and writer cases. Strict types, controller structure and whitespace passed. Rechecking the original PNG trace separately.
