---
id: T1090
title: Files — Let Save recover from an unsuccessful first destination check
status: done
owner: Files session agent
area: apps
created: 2026-12-23
updated: 2026-12-24T03:02Z
parent: T659
---

## Goal

A first read of a typed or suggested Save destination can fail before the folder changes. Find out whether someone can retry it without retyping or navigating.

Keep a failed read from authorizing any write. Reuse the explicit destination review from T1087 if the draft would otherwise be stuck.

## Done when

- [x] Reproduce the first failed check in a generated Home. Show what the presenter can offer, and keep the name, filter and directory unchanged.
- [x] If needed, expose a deliberate retry without automatically checking again. Preserve the evidence Kit needs for a listed file. Retain separate Save and Replace decisions and cover delayed replies.
- [ ] Review on the combined controller. Verify both Linux targets before landing any code with Kit. Presentation stays in T659.

## Log

- 2026-12-23T22:46Z started
- 2026-12-23T22:46Z Checking failed and contradictory first reads of both typed and suggested Save destinations. Replaying separately with T1088 on the same generated inputs.
- 2026-12-23T22:48Z Reproduced both cases on signed T1087. A thrown first lookup for a suggested name and a missing answer for a listed typed filename each left Save open after one read. Neither the request nor the mounted presenter offered review. Name, folder and filter remained unchanged.
- 2026-12-23T22:48Z checked: Reproduce the first failed check in a generated Home. Show what the presenter can offer, and keep the name, filter and directory unchanged.
- 2026-12-23T22:49Z After a failed first read, the store now publishes the unchanged draft with the existing review action. It retires only the read belonging to that draft. All 29 focused checks passed, including a reply after a filter change and editing away and back to the same name.
  - The T963 refusal test now compares every displayed field and checks both stale and current actions. The old object identity assertion would have prevented the presenter from learning that retry is available.
- 2026-12-23T22:49Z checked: If needed, expose a deliberate retry without automatically checking again. Preserve the evidence Kit needs for a listed file. Retain separate Save and Replace decisions and cover delayed replies.
- 2026-12-23T22:50Z Scoped types and structure passed for 39 Files sources in each Linux arm64 run. The nine suites passed 209 tests on T1087 with the fix and 217 with the signed T1088 change applied separately. Both skipped one macOS-only case.
  - Verified the three-file review patch and tested file hashes. The mounted chooser asked for review after the delayed answer, then required Save and separate Replace before one controlled choice.
- 2026-12-23T22:50Z blocked: Waiting for Apps review before signing and joint Kit checks on both Linux targets.
- 2026-12-23T22:51Z unblocked: Apps reproduced both original failures, verified the combined replay and approved signing the three-file patch locally.
- 2026-12-23T22:51Z Signed 1732b50fc6be491408bf1413cce3b6138df7e201 locally on kit/t1090-save-retry with [skip ci]. Verified the SSH signature, parent 160170240, exact reviewed patch and all three tested file hashes. The worktree is clean.
- 2026-12-23T22:51Z blocked: Waiting for the joint Kit workflow on both Linux targets and coordinator landing.
- 2026-12-23T22:51Z Confirmed both failures on the T1087 base and replayed with T1088. The corrected controller passed 217 checks on Linux arm64 with one macOS-only skip. Verified the signature and exact three-file patch at 1732b50fc. Sent to Kit for the next available combined run.
- 2026-12-23T22:56Z Kit included the reviewed 1732b50fc change in the sixth combined tree with T1087 and T1088. Keep both target checks open.
- 2026-12-24T02:26Z Kit landed a4a528aa0 in b6fe0bf4e while x86_64 was still building. Compared all of apps and kit with 584242e90 in 51486420154. Both directories match. The arm64 and macOS checks passed.
- 2026-12-24T02:26Z blocked: On main. Waiting for the x86_64 result of 51486420154 before closing this task.
- 2026-12-24T03:02Z Run 51486420154 on 584242e90 passed on both Linux targets. Kit reported 492 Files tests passed and one skipped per target, with no failures.
  - The apps and kit directories match the merge at b6fe0bf4e. Kit agreed to wait for both results before the next merge.
- 2026-12-24T03:02Z done

## Result

If the initial destination check fails, Save keeps the name, location and filter. A deliberate retry uses current evidence and still requires confirmation. T659 retains the window. Landed at a4a528aa0.

Both Linux suites passed. The final item remains unchecked because x86_64 finished after landing.
