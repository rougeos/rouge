---
id: T1054
title: Files — Keep a new row’s Open separate from a previous default change
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-23
updated: 2026-12-23T21:21Z
blocked: Paused for the T1050 update to the Kit T1051 writer. Preserved both lost invocations with the old guard. The changed guard still needs its run after a test copy checksum mismatch.
parent: T1002
---

## Goal

T1002 and T1050 both changed the first render after switching rows. T1050 also requires an explicit writer from the root. Bring the two controller changes together in isolation before connecting the chooser.

If a person sets a default for one file and quickly invokes another row, the new action has to apply to that exact row once. Neither reply for the previous item should appear on the new selection. Keep the visual sample unchanged.

## Done when

- [ ] With the real controller, exercise a row invoked as selection changes while the last launch or preference write is waiting. Cover choosing an app, a folder, a stale listing, selection changes, cancellation and a late reply. No implicit save or duplicate launch.
- [ ] Run the existing row, Open and multiple selection checks with Kit’s proposed writer in an isolated test copy. Verify the tested changes are limited to the Files controller and tests. Leave T1001 and the T644 design and installed review open.

## Log

- 2026-12-23T21:19Z started: Replaying the T1002 row action with the T1050 writer in isolation. First test the old request guard with a reply pending, then check both reply orders on the new row.
- 2026-12-23T21:20Z On the T1050 guard, 51 of 55 checks passed. Both new cases dropped the next row when the earlier launch or save was still waiting. The earlier T1002 cases also lost the next Open after a missing file and a slow reply.
  - The first layout had already cleared the old row. The request compared against the old display even though the new row was eligible.
- 2026-12-23T21:20Z The first two reproductions failed on the T1050 display check as expected. Keep the updated test host from the follow-up to T1050 when bringing the branches together.
- 2026-12-23T21:21Z blocked: Paused for the T1050 update to the Kit T1051 writer. Preserved both lost invocations with the old guard. The changed guard still needs its run after a test copy checksum mismatch.
