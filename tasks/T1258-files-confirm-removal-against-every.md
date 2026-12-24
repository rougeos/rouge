---
id: T1258
title: Files — Confirm removal against every installed branch of an app
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T09:09Z
parent: T771
---

## Goal

Use Kit T1254 to bind both choices in the existing nonvisual Files removal model to the complete set of installations. Moving an app to Trash must never authorize acting on another version added after the question appeared.
Keep the preview unchanged. Preserve T1239 and all existing checks on system apps and data. Do not call a live service or enable erasure.

## Done when

- [x] Use the actual Kit reader and installationsOf. Check one branch, several, unrecorded branches and older replies. Check what happens when the order changes, an installation is replaced or a branch appears or disappears before the answer or at receipt.
- [x] Keep data by default. Show both choices refusing on uncertain evidence, with a fresh confirmation after a change. Run the focused checks and types and report integration dependencies.

## Log

- 2026-12-24T05:40Z started
- 2026-12-24T05:41Z The Files model still checks a single installation and permits Keep for explicit not-recorded. The T516 contract now requires the entire set even for Keep. Testing the public T1254 reader in isolation on 46e65381a with the e62bb126e Kit delta.
- 2026-12-24T05:42Z The public reader with generated answers refused an empty installation and missing branch list. Repeated installation IDs did pass installationsOf, and List kept only the first row for duplicate app IDs. Reported both to the coordinator. Files can reject repeats in the set but cannot see a discarded row.
- 2026-12-24T05:43Z Sent both ambiguous lists to Kit. The change in 58dc1475c makes installationsOf return undefined when the app is repeated in List and when two branches claim one installation. Recheck with that reader.
- 2026-12-24T05:43Z The isolated Files checks passed all 12 cases with e62bb126e. They now use the public reader and installationsOf at both ends, compare whole sets regardless of order, and require a new question after any set change. Replaying with Kit’s duplicate handling at 58dc1475c.
- 2026-12-24T05:43Z Verified Kit 58dc1475c. Duplicate app rows and repeated branch markers now give no proof, and no duplicate logic is needed in Files. The reader still accepts an empty app ID, which Files rejects.
  - Both choices require complete proof. Keep is the default but still needs confirmation. Reordering preserves the question, and a genuine change requires a fresh one before or at simulated delivery.
  - Files types, 12 Files checks and 4 Kit List checks passed. Replay with bash build/t1258/replay. Only the Files model and its test changed. No live recipient, data changes or design edits.
- 2026-12-24T05:43Z checked: Use the actual Kit reader and installationsOf. Check one branch, several, unrecorded branches and older replies. Check what happens when the order changes, an installation is replaced or a branch appears or disappears before the answer or at receipt.
- 2026-12-24T05:43Z checked: Keep data by default. Show both choices refusing on uncertain evidence, with a fresh confirmation after a change. Run the focused checks and types and report integration dependencies.
- 2026-12-24T05:44Z Replayed Files types, 12 removal checks and four Kit examples using 58dc1475c. Both repeated app rows and repeated identifiers now yield no proof. Reviewed and signed c9332cfbf, comparing the exact two Files files with the tested patch.
  - Use only on a tree with Kit T1254 including 58dc1475c. The receiving service is simulated. Both Linux runs and landing remain.
- 2026-12-24T05:44Z blocked: Waiting for Kit T1254 and the shared check on both Linux targets before landing.
- 2026-12-24T05:49Z Kit accepted the dependency at 58dc1475c and will take c9332cfbf with it once OS T516 lands. T1263 checks the handoff from the desktop app list to the question.
- 2026-12-24T07:12Z Updated the Files spec for the full installation set required by T516 and Kit T1254. The earlier single-identifier wording could permit a request on an incomplete list. Distinguish missing branch information from missing data association and an unknown data size.
- 2026-12-24T08:52Z blocked: Landed on main in d65ad477f. The arm64 checks passed. Waiting for the x86_64 half of 51544126181.
- 2026-12-24T09:09Z unblocked
- 2026-12-24T09:09Z Checked the change on main at d65ad477f. The Apps tree matches 424c7cddf. Arm64 passed first and x86_64 verification finished after Kit landed the batch.
  - T1320 records the passing app and Files window checks on both targets. T1351 tracks the separate Kit name reader failure.
- 2026-12-24T09:09Z done

## Result

Files checks the complete set of installations before removal and keeps data by default. Deleting data still needs OS T770. Landed in d65ad477f.
