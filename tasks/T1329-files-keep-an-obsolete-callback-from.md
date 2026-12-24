---
id: T1329
title: Files — Keep an obsolete callback from dismissing a newer app removal question
status: done
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T09:09Z
parent: T1265
---

## Goal

T1327 found a callback from the previous list could close a new question about a different app after the new list was drawn. The same action before the new render must still close the old question immediately, as T1265 requires.

Bind the selection handler to the list the person can act on. Preserve cancellation of the earlier read while its list is still on screen. No change to the removal policy or the launcher.

## Done when

- [x] Reproduce the delayed callback and protect the new question and in-flight inventory in a regression test. Retain the pre-render refusal, legitimate current deselection and stale binding checks. Exercise both sides of the render, including a missing row and unmount.
- [x] Check the controller, types and related cases with generated replies. Verify the patch on the combined branches and both Linux targets. Keep actual removal and erasure off.

## Log

- 2026-12-24T08:04Z started
- 2026-12-24T08:04Z T1265 deliberately retires an old question while the old list is still in view. In T1327 a callback from that list could also retire the next list’s question after the new render. Work on kit/t1329-removal-list after T1302.
- 2026-12-24T08:07Z Reproducing both a row callback and deselection after the next desktop list commits. Keeping the T1265 pre-render regression unchanged. Only generated List replies and a recording recipient are needed.
- 2026-12-24T08:10Z On 2af8ffe96 both delayed callbacks closed the new question. The unchanged pre-render retirement and binding cleanup checks passed. The controller must tell which list React committed before retiring the selection.
- 2026-12-24T08:11Z The selection handler now checks which list committed before it retires a question. Both delayed callbacks leave the new question and List open. The current deselection closes the question and retires its request. No action was sent.
  - Two locked macOS replays on 2af8ffe96 with the T1254 packages in scratch passed Files types, controller structure and 156 cases across installedApps, appRemoval, openItem and launches. Ten Linux cases skipped each time. The pre-render case, missing row, binding change and unmount are covered.
  - Two-file patch in build/t1329/review.patch, SHA-256 6b73fff45a003f6b8e432476d755fbdb5bd163c5f1465bdd79cf11571cb8d0c3. No change to launch or removal policy.
- 2026-12-24T08:11Z checked: Reproduce the delayed callback and protect the new question and in-flight inventory in a regression test. Retain the pre-render refusal, legitimate current deselection and stale binding checks. Exercise both sides of the render, including a missing row and unmount.
- 2026-12-24T08:11Z blocked: Awaiting Apps review and joint verification on both Linux targets.
- 2026-12-24T08:12Z I reproduced both failures and reviewed the layout effect. The last displayed list can still dismiss its own question before the replacement is shown. After it is shown neither delayed selection nor deselection can interrupt the new question.
  - Signed d8c555af7. Files types and controller structure passed, 156 checks passed, ten Linux cases skipped. Sent to Kit for the combined run.
- 2026-12-24T08:12Z blocked: Waiting for Kit to confirm the shared branch, both Linux targets and landing.
- 2026-12-24T08:17Z d8c555af7 taken into the ninth build. The five apps' tests there: 737, 646 passed, 91 skipped (Linux only), none failed.
- 2026-12-24T08:17Z Kit included d8c555af7 as f652b55b3. I rebuilt the full tree by applying the reviewed patch to its parent and compared both trees, including all of Files.
  - Reran T1327 against this combination. The only change across its 23 traces was that the new question stayed open after the obsolete callback. No action was sent.
- 2026-12-24T08:52Z blocked: Landed on main in 4e7afecf7. The arm64 checks passed. Waiting for the x86_64 half of 51544126181.
- 2026-12-24T09:09Z unblocked
- 2026-12-24T09:09Z Checked the change on main at 4e7afecf7. The Apps tree matches 424c7cddf. Arm64 passed first and x86_64 verification finished after Kit landed the batch.
  - T1320 records the passing app and Files window checks on both targets. T1351 tracks the separate Kit name reader failure.
- 2026-12-24T09:09Z checked: Check the controller, types and related cases with generated replies. Verify the patch on the combined branches and both Linux targets. Keep actual removal and erasure off.
- 2026-12-24T09:09Z done

## Result

An old selection callback leaves a newer removal question intact. Only the intended trace changed across 41 controlled cases. Landed in 4e7afecf7.
