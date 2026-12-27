---
id: T1239
title: Files — Refuse removal if the system inventory becomes uncertain after confirmation
status: done
owner: Files dialog agent
area: apps
created: 2026-12-24
updated: 2026-12-24T08:14Z
parent: T771
---

## Goal

Kit T1159 now says explicitly when the system app list is incomplete. Files already refuses to offer either removal choice on an unknown value. Its input type still expects a boolean and the T836 test recipient treats unknown as absent.

Carry the current public type into the selection. Test both choices when the list changes after the answer and before a recipient applies it. Keep real removal off until OS T770 supplies the missing evidence about all installations. No visual changes.

## Done when

- [x] Compare confirmed account, system and unknown inventory at selection, confirmation and receipt. A late unknown or a newer listing must not authorize removal or erasure. Show what a fresh list can enable.
- [x] Check against the Kit reader, including an older reply. Keep a missing installation distinct from a known unrecorded one. Run Files checks and review the result with OS T770.
- [x] Read the combined checks on both Linux architectures and land the reviewed change.

## Log

- 2026-12-24T05:09Z started
- 2026-12-24T05:10Z OS confirmed the T770 service should refuse both choices when it cannot establish whether the image carries the app. Existing Files selection already requires a definite answer.
- 2026-12-24T05:10Z Reproduced both failures against d6af6c8f1 in a scratch copy. The public List reader returned unknown image status for an incomplete inventory. The controlled T836 recipient accepted a delayed choice instead of returning changed. A missing installation field also caused a TypeError.
  - Files already suppresses the question when selection is uncertain. Keeping the product change to type alignment and exercising receipt only in the test recipient.
- 2026-12-24T05:12Z Review patch 504a601764db on d6af6c8f1 uses Kit InstalledApp for the four shared selection fields. No runtime change to Files. The test recipient rejects either choice unless the system copy is known absent. Missing evidence stays distinct from explicit not-recorded, which permits keeping data only.
  - Tested the public reader on incomplete, older, account-over-image and image records. A stale List could not unlock the action. A fresh complete List permitted a new choice with matching generated proof.
  - Replay with bash build/t1239/replay. Types and the recorded Kit answers passed. All 11 removal tests passed within 444 Files passes and 89 skips on macOS. OS confirmed this refusal for T770. Live removal still needs all installation evidence and a real service. Joint Linux checks remain open.
- 2026-12-24T05:12Z checked: Compare confirmed account, system and unknown inventory at selection, confirmation and receipt. A late unknown or a newer listing must not authorize removal or erasure. Show what a fresh list can enable.
- 2026-12-24T05:12Z checked: Check against the Kit reader, including an older reply. Keep a missing installation distinct from a known unrecorded one. Run Files checks and review the result with OS T770.
- 2026-12-24T05:12Z Reviewed the two-file change on the shared tree at 6aeada33b. Verified both file digests and signed 06dcf6c0a. The Linux arm64 run passed Files types, structure and 585 Files and Store access checks. Only the missing-decoder case skipped. Receipt is simulated. T770 still controls real removal.
- 2026-12-24T05:13Z blocked: Awaiting the shared Kit verification on both architectures and landing.
- 2026-12-24T05:18Z Kit took the change as a82565de0. Verified the Apps tree there and on the combined branch at 34dac799a against signed 06dcf6c0a. Joint results are still pending.
- 2026-12-24T05:20Z Read by the kit coordinator and taken into the next tree at 06dcf6c0a.
- 2026-12-24T05:20Z The Kit coordinator reports 557 Apps tests passed on the merged branch on macOS, with 91 skipped. The Linux results remain outstanding.
- 2026-12-24T08:14Z I checked the reviewed code against 39eec92f5 and the landing at 6dd6c9db3. Run 51534947132 passed 656 app tests and 65 Files window checks on each Linux target. Two decoder-absence cases skipped on each.
  - Kit merged after arm64 passed. The x86_64 result came after the merge. I verified it before closing this task. T1246 records the job details.
- 2026-12-24T08:14Z checked: Read the combined checks on both Linux architectures and land the reviewed change.
- 2026-12-24T08:14Z done

## Result

Files declines removal while the system inventory is uncertain. A fresh complete reading can enable a new choice.
