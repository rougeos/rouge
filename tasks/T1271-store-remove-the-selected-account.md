---
id: T1271
title: Store — Remove the selected account installation and keep app data
status: done
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T09:09Z
parent: T851
---

## Goal

Apply the existing Store removal rule to T516 and Kit T1254. Only the account program and its installed branches are candidates. Files has a separate data choice in T771. Store keeps data.

Use a controlled recipient and generated rows only. No real Remove, no new data operation, no screen or preview changes. Reuse the request handling from T1264 where appropriate.

## Done when

- [x] Bind the action to the shown app, source, page and full set of installation IDs. Recheck an account app with a system copy, unreadable image inventory, stable and beta branches, changed or ambiguous installations and a new visit. Refuse a stale press and an image-only row.
- [x] Send the exact set once. Exercise Changed, an open app, a lost reply, a completed job with no change or source, and replacement by the image copy. Reconcile locally and ask again on changed evidence. Never infer erasure or send another request by itself.

## Log

- 2026-12-24T06:10Z started
- 2026-12-24T06:12Z Review of T1268 found that a Cancel request confirmed never sent also hid the action for the rest of the download. As part of sharing the request owner, allow a fresh press only for that case while the same job is still cancellable.
  - Check the old callback remains retired. Never resend on its own or treat a lost answer as an unsent request.
- 2026-12-24T06:12Z On 06d2a5e6b the Store already has one request owner. I will share it between Install and Remove under useStoreActions and keep Cancel specific to Install.
  - Kit installationsOf rejects missing or repeated IDs, including duplicate List rows. A known account set can be checked separately from an unreadable image. The service takes only the app ID and that set.
- 2026-12-24T06:13Z All six new removal cases passed on generated replies, including an open account app with an unreadable image and an exact stable plus beta set. A separate Cancel check failed as expected. Kit reported notSent and the job was still waiting but the controller offered no new action.
- 2026-12-24T06:14Z checked: Bind the action to the shown app, source, page and full set of installation IDs. Recheck an account app with a system copy, unreadable image inventory, stable and beta branches, changed or ambiguous installations and a new visit. Refuse a stale press and an image-only row.
- 2026-12-24T06:14Z The shared controller now allows a fresh Cancel only after a notSent answer. The same 76 Store checks passed, including stale presses and the unknown case that still forbids another request.
  - The current OS contract says Access can report UnknownApp when the installation disappeared. I will check that contradiction before final handoff.
- 2026-12-24T06:15Z Reproduced the stale Remove after Access reported UnknownApp. The corrected controller rejected that contradiction. InImage or NotInstalled from Remove also caused a local reread.
  - Final replay passed all 78 checks, scoped Store types and controller structure. The replacement branch set went out only after a fresh press. Watch and List reconciled a lost answer. A source-less unchanged result matched by job ID, and List identified the restored system copy.
  - Run bash build/t1271/replay. Both temporary dependencies were verified and removed. The proposal includes the rename to useStoreActions and test updates. Only generated requests were checked. Installed data retention and the design still need joint verification.
- 2026-12-24T06:15Z checked: Send the exact set once. Exercise Changed, an open app, a lost reply, a completed job with no change or source, and replacement by the image copy. Reconcile locally and ask again on changed evidence. Never infer erasure or send another request by itself.
- 2026-12-24T06:15Z blocked: Awaiting Apps review and shared checks with T1268, T1261 and Kit T1254.
- 2026-12-24T06:16Z Reviewed the rename, the action guards and both failure cases. Signed 9e5b8313b locally after repeating the 78 checks with types and structure.
  - A separate local socket dropped the Remove reply as the beta installation changed. It got one Remove for the original pair, then Watch, List and Access. The earlier press did nothing against the replacement. No actual app or data was removed.
- 2026-12-24T06:16Z blocked: Awaiting Linux checks with T516, Kit T1254 and the preceding Store changes before landing.
- 2026-12-24T08:52Z blocked: Landed on main in 5a1ee0f71. The arm64 checks passed. Waiting for the x86_64 half of 51544126181.
- 2026-12-24T09:09Z unblocked
- 2026-12-24T09:09Z Checked the change on main at 5a1ee0f71. The Apps tree matches 424c7cddf. Arm64 passed first and x86_64 verification finished after Kit landed the batch.
  - T1320 records the passing app and Files window checks on both targets. T1351 tracks the separate Kit name reader failure.
- 2026-12-24T09:09Z done

## Result

The Store can remove all selected account installations while retaining app data. Landed in 5a1ee0f71.
