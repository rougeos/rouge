---
id: T1054
title: Files — Keep a new row’s Open separate from a previous default change
status: done
owner: Files session agent
area: apps
created: 2026-12-23
updated: 2026-12-24T03:02Z
parent: T1002
---

## Goal

T1002 and T1050 both changed the first render after switching rows. T1050 also requires an explicit writer from the root. Bring the two controller changes together in isolation before connecting the chooser.

If a person sets a default for one file and quickly invokes another row, the new action has to apply to that exact row once. Neither reply for the previous item should appear on the new selection. Keep the visual sample unchanged.

## Done when

- [x] With the real controller, exercise a row invoked as selection changes while the last launch or preference write is waiting. Cover choosing an app, a folder, a stale listing, selection changes, cancellation and a late reply. No implicit save or duplicate launch.
- [x] Run the existing row, Open and multiple selection checks with Kit’s proposed writer in an isolated test copy. Verify the tested changes are limited to the Files controller and tests. Leave T1001 and the T644 design and installed review open.

## Log

- 2026-12-23T21:19Z started: Replaying the T1002 row action with the T1050 writer in isolation. First test the old request guard with a reply pending, then check both reply orders on the new row.
- 2026-12-23T21:20Z On the T1050 guard, 51 of 55 checks passed. Both new cases dropped the next row when the earlier launch or save was still waiting. The earlier T1002 cases also lost the next Open after a missing file and a slow reply.
  - The first layout had already cleared the old row. The request compared against the old display even though the new row was eligible.
- 2026-12-23T21:20Z The first two reproductions failed on the T1050 display check as expected. Keep the updated test host from the follow-up to T1050 when bringing the branches together.
- 2026-12-23T21:21Z blocked: Paused for the T1050 update to the Kit T1051 writer. Preserved both lost invocations with the old guard. The changed guard still needs its run after a test copy checksum mismatch.
- 2026-12-23T21:22Z started: Resuming with the public Kit 14601f8bc writer. Bringing the T1050 test update into scratch only, with the isolated row work on the existing signed base.
- 2026-12-23T21:23Z The T1050 update is now signed as f87519ac4. Moving the row work onto that tip and testing the new Kit record reply.
- 2026-12-23T21:23Z unblocked: The signed writer follow-up is available. The new row checks are running against it.
- 2026-12-23T21:23Z On f87519ac4 with Kit 14601f8bc, the old guard still sent only two requests instead of three in either reply order. Four checks failed out of 61.
  - Filtering display by the current target before checking the request fixed all four. All 61 Open checks, Files types and structure checks on 38 sources passed. The copied source and Kit hashes matched. The exact byte row received one ordinary Open. Only the first row wrote a choice. Cancel targeted the second request, and the late answer stayed off that row.
- 2026-12-23T21:23Z checked: With the real controller, exercise a row invoked as selection changes while the last launch or preference write is waiting. Cover choosing an app, a folder, a stale listing, selection changes, cancellation and a late reply. No implicit save or duplicate launch.
- 2026-12-23T21:24Z checked: Run the existing row, Open and multiple selection checks with Kit’s proposed writer in an isolated test copy. Verify the tested changes are limited to the Files controller and tests. Leave T1001 and the T644 design and installed review open.
- 2026-12-23T21:24Z Repeated 61 Open tests alongside the 61 additional T1044 replay cases. All passed in isolation. The proposed diff against f87519ac4 touches useOpenItem, useOpenRow and openItem.test.mjs only. Evidence and replay are in build/t1054.
  - T1001 Table eligibility and editing, the T644 chooser connection, design, installed behavior and accessibility remain open. A different listing can drop an unsent action. Files cannot detect a replacement the listing has not shown.
- 2026-12-23T21:24Z blocked: Waiting for Apps review of the controller and tests before signing.
- 2026-12-23T21:24Z started: Apps approved the three-file change. The working copy matches the reviewed patch and tested source hashes. Signing the local branch.
- 2026-12-23T21:25Z Signed ce0a8a43c967801f25939a9f5217af079ac9eef9 on kit/t1054-files-invoke. Verified the SSH signature and direct parent f87519ac4. The staged and committed patches match the approved three-file diff, and the committed sources match all three tested hashes. Clean worktree, no push or preview change.
- 2026-12-23T21:25Z blocked: Waiting for T1002 and T644 integration, Table eligibility from T1001 and the joint Kit and Files checks.
- 2026-12-23T21:26Z Verified the signature, parent f87519ac4 and exact reviewed diff in ce0a8a43c. The local branch was clean. The corrected guard passed 61 Open and 61 replay cases. No registered preview changed.
- 2026-12-23T23:02Z unblocked: Kit T1001 and the explicit default writer are on main. Checking the reviewed controller on their actual combined versions, leaving the design and document action disconnected.
- 2026-12-23T23:02Z Verified the signature of ce0a8a43c and reapplied the patch alone on 1d6eea856 with T1001, T1050 and the actual public writer. The four dropped invocations reproduced on the previous guard. Both sets of 61 passed with this change. Types and structure passed. No interface substitutions.
  - Sent the controller to Kit for the next joint checks. T644 still owns the appearance and actual table wiring.
- 2026-12-23T23:02Z blocked: Waiting for joint Kit checks on both Linux targets and landing of the nonvisual change.
- 2026-12-23T23:03Z Kit confirmed the controller is in the sixth tree on top of T1050. Files type checks and 404 tests passed there. No document action is exposed in the browser.
- 2026-12-24T02:26Z Kit landed cc7ecc8ab in b6fe0bf4e while x86_64 was still building. Compared all of apps and kit with 584242e90 in 51486420154. Both directories match. The arm64 and macOS checks passed.
- 2026-12-24T02:26Z blocked: On main. Waiting for the x86_64 result of 51486420154 before closing this task.
- 2026-12-24T03:02Z Run 51486420154 on 584242e90 passed on both Linux targets. Kit reported 492 Files tests passed and one skipped per target, with no failures.
  - The apps and kit directories match the merge at b6fe0bf4e. Kit agreed to wait for both results before the next merge.
- 2026-12-24T03:02Z done

## Result

An Open request for a new row survives an earlier default-app change or launch. A late reply cannot launch the new document twice. The real Table and desktop actions remain in T644. Landed at cc7ecc8ab.

Both Linux suites passed. Kit landed the change before the x86_64 result.
