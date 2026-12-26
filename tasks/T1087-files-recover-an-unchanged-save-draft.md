---
id: T1087
title: Files — Recover an unchanged Save draft after the folder refreshes
status: done
owner: Files session agent
area: apps
created: 2026-12-23
updated: 2026-12-24T03:02Z
parent: T659
---

## Goal

In T1085 a second dialog created a folder. The first kept its draft and selection but could no longer confirm. A person should be able to review the current destination without deleting and retyping the name.

Keep the first observation through Replace. A refresh must never silently accept a different parent or file. Keep layout, real grants and any decision on replacement policy separate.

## Done when

- [x] Reproduce with two dialogs and an unrelated folder change in a generated Home. Keep the original name, location and filter. Tell the presenter when the displayed destination needs a fresh review.
- [x] Support deliberate review of the current destination without automatic confirmation. Require a separate Save and, for an existing file, a fresh Replace decision. Reject stale actions and late replies after navigation, a new listing, cancellation or an edit.
- [ ] Exercise new and occupied names, hidden conflicts, changed parents and concurrent dialogs. Check scoped types, the controller and both Linux targets before landing with Kit. Leave design and input checks in T659.

## Log

- 2026-12-23T22:35Z started: Reproducing two pending Save requests across sibling folder creation. Checking the boundary between a deliberate destination review, Save and Replace.
- 2026-12-23T22:37Z Reproduced on 6cf9469eb with two Save dialogs and real folder creation in a generated Home. The first kept its selected picture, name, folder and filter. A fresh Save made no read and no pin, and there was no action to review the hidden destination.
- 2026-12-23T22:39Z The first review action recovered after a missing read. A controlled failed lookup for a new name exposed a second case. The dialog retained that answer and lost the review action despite having no valid evidence for Save.
  - Sharing the original Save evidence predicate with review, retaining failed and unavailable identity results for listed files only.
- 2026-12-23T22:39Z checked: Reproduce with two dialogs and an unrelated folder change in a generated Home. Keep the original name, location and filter. Tell the presenter when the displayed destination needs a fresh review.
- 2026-12-23T22:43Z All 27 focused Save and Replace checks passed. The broader Linux arm64 run passed 207 tests and skipped one macOS-only case. Files types and structure passed across 39 sources.
  - Review takes one observation, keeps retry available after unusable replies and never confirms. A new view needs its own Save and any required Replace. Late observations closed their handles without passing a choice to the controlled service.
- 2026-12-23T22:43Z checked: Support deliberate review of the current destination without automatic confirmation. Require a separate Save and, for an existing file, a fresh Replace decision. Reject stale actions and late replies after navigation, a new listing, cancellation or an edit.
- 2026-12-23T22:43Z blocked: Waiting for Apps review before signing and joint Kit verification.
- 2026-12-23T22:45Z unblocked: Apps approved the four-file patch after replay. Signing the reviewed change on the local branch.
- 2026-12-23T22:46Z Signed 160170240f764e9afc7aaf4744721a76c392ee76 locally on kit/t1087-save-review with [skip ci]. Verified the signature, parent 6cf9469eb, exact reviewed patch and all four tested file hashes. The worktree is clean.
- 2026-12-23T22:46Z blocked: Waiting for the joint Kit workflow on both Linux targets and coordinator landing.
- 2026-12-23T22:46Z Reproduced the missing review and the lost retry after a failed answer. Checked the signed patch 160170240 against the replay and combined it with T1088. Linux arm64 passed 215 checks with one macOS-only skip. Files types and structure passed. Requested joint verification from Kit.
- 2026-12-23T22:47Z Kit confirmed both changes are in the sixth combined tree. Its local types and Files checks passed. The full workflow is pending.
- 2026-12-24T02:26Z Kit landed 482ac44b9 in b6fe0bf4e while x86_64 was still building. Compared all of apps and kit with 584242e90 in 51486420154. Both directories match. The arm64 and macOS checks passed.
- 2026-12-24T02:26Z blocked: On main. Waiting for the x86_64 result of 51486420154 before closing this task.
- 2026-12-24T03:02Z Run 51486420154 on 584242e90 passed on both Linux targets. Kit reported 492 Files tests passed and one skipped per target, with no failures.
  - The apps and kit directories match the merge at b6fe0bf4e. Kit agreed to wait for both results before the next merge.
- 2026-12-24T03:02Z done

## Result

Save keeps an unchanged draft after a directory refresh. Review, Save and any new Replace remain separate actions. The window remains in T659. Landed at 482ac44b9.

Both Linux suites passed. The final item remains unchecked because x86_64 finished after landing.
