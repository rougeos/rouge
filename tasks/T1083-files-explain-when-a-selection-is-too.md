---
id: T1083
title: Files — Explain when a selection is too large to attach
status: done
owner: Files session agent
area: apps
created: 2026-12-23
updated: 2026-12-24T03:02Z
parent: T659
---

## Goal

Selecting 1,001 files now keeps all of them selected, but Attach refuses the choice silently. Give the dialog the reason and the limit from the same rules that protect the answer.

Keep navigation separate from attaching documents. Prepare the controller for T659 without choosing a visual treatment.

## Done when

- [x] Reproduce the silent refusal and distinguish an oversized file selection from an empty, mixed, stale or still filtering selection. A folder can still open.
- [x] Use the same eligibility rule for the visible state and submission. Verify recovery at 1,000 in displayed order, including after filtering, and keep single-file Open and Save working. Run focused tests and scoped types.
- [x] Review the controller, verify both Linux architectures and land with Kit. The design and real input checks stay in T659.

## Log

- 2026-12-23T22:28Z started: Checking the silent refusal on the signed Select All branch. Tracing the limits on observation and confirmation through deliberate filter changes.
- 2026-12-23T22:31Z On c02cc60c3, confirming 1,001 files kept the full selection and made no pin. The dialog controller gave no reason for the refusal.
  - A filter can reduce that selection to 1,000 without a prior observation. Keep the existing requirement for explicit selection and report that condition as well.
- 2026-12-23T22:33Z The dialog now reports the exact desktop limit for a distinct visible file selection. A narrowed choice without evidence asks for explicit selection again. The unobserved route can confirm the exact filtered names directly.
  - The controlled desktop check made one observation and one ordered pin for 1,000. A failed observation requested fresh evidence, while a late failure for an older choice left the new one intact.
- 2026-12-23T22:33Z checked: Reproduce the silent refusal and distinguish an oversized file selection from an empty, mixed, stale or still filtering selection. A folder can still open.
- 2026-12-23T22:33Z checked: Use the same eligibility rule for the visible state and submission. Verify recovery at 1,000 in displayed order, including after filtering, and keep single-file Open and Save working. Run focused tests and scoped types.
- 2026-12-23T22:33Z The offline Linux arm64 replay passed all eight focused cases. Across nine related suites, 203 tests passed, one macOS-only case skipped, and scoped types and structure passed for 39 Files sources.
  - Four files on c02cc60c3 have review SHA-256 18d94a5b371252b382bd8d8c9798f655944e2255c1c48b1c01d260c4a52c3d3d. T659 retains presentation and live keyboard and menu checks.
- 2026-12-23T22:33Z blocked: Waiting for Apps review before signing and joint Kit verification.
- 2026-12-23T22:34Z unblocked: Apps reviewed and replayed the original missing explanation and the corrected Linux checks. Approved the reviewed patch for local signing.
- 2026-12-23T22:35Z Signed 6cf9469ebd15dfad14de7a3ff3b48a5943f3734e locally on kit/t1083-attach-limit with parent c02cc60c355f739e8e4c1ccc46d90126b199baf2.
  - Verified the SSH signature, tested hashes of all four files and exact reviewed diff. The worktree is clean. No push.
- 2026-12-23T22:35Z blocked: Waiting for the joint Kit workflow on both Linux targets and coordinator landing.
- 2026-12-23T22:35Z I reproduced the missing reason on the parent, then replayed 203 passing checks and one macOS-only skip. Types and structure passed. With identity checks enabled, filtering 1,001 files down to 1,000 correctly requires a fresh selection before submission.
  - Verified the signature, parent and exact diff on 6cf9469eb. Sent to Kit after T1081. T659 retains user-facing copy and real input.
- 2026-12-24T02:26Z Kit landed 65a663377 in b6fe0bf4e while x86_64 was still building. Compared all of apps and kit with 584242e90 in 51486420154. Both directories match. The arm64 and macOS checks passed.
- 2026-12-24T02:26Z blocked: On main. Waiting for the x86_64 result of 51486420154 before closing this task.
- 2026-12-24T03:02Z Run 51486420154 on 584242e90 passed on both Linux targets. Kit reported 492 Files tests passed and one skipped per target, with no failures.
  - The apps and kit directories match the merge at b6fe0bf4e. Kit agreed to wait for both results before the next merge.
- 2026-12-24T03:02Z checked: Review the controller, verify both Linux architectures and land with Kit. The design and real input checks stay in T659.
- 2026-12-24T03:02Z done

## Result

Attach now distinguishes too many files from an empty or stale selection. The same check governs submission and recovers when the selection returns to 1,000. T659 retains the visible message. Landed at 65a663377.

Both Linux suites passed. Kit landed the change before the x86_64 result.
