---
id: T921
title: Files — Open a selection of documents in one request
status: done
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-23T18:50Z
parent: T644
---

## Goal

A person selects sixteen photos in Files and opens them together. Use one Kit openFiles call so the receiving app gets the group. T713 already handles one document. Preserve that behavior and keep browser state intact.

Start with the nonvisual default-open operation for documents. Keep folder navigation separate. Use generated listings and a controlled recipient. Do not start an installed viewer on the test host.

T850 owns grouping by app. T685 covers how Preview displays more than one document. This work changes no default.

## Done when

- [x] Send sixteen documents to Kit in order with their exact byte paths. Honor MAX_FILES before sending and exercise the limit and one above it.
- [x] Keep each answer attached to its item, including a missing default, cancellation before or after delivery and a partial refusal. Ignore stale requests after navigation, row replacement or a different selection. Never reopen successful or uncertain items automatically.
- [ ] Review the controller against Kit T850 and land after both Linux results. Keep native window and chooser interaction with the design review in T644.

## Log

- 2026-12-23T16:51Z Kit confirmed the ordered result contract at 338c60bec. Even below 256 files, a single-file viewer needing more than sixteen launches may receive a refusal for its group. Other apps can still accept theirs.
  - Ask during the original press and keep the abort signal. Kit says a newly started app may still open behind Files until an ordinary window can supply an activation token.
- 2026-12-23T16:51Z started: Assigned the Files controller and controlled open checks. Keep the T850 package candidate separate from the pending single-document checks.
- 2026-12-23T16:51Z Checked T713 and T850 and found no overlapping change. I’m keeping the single-item controller intact and sharing its exact path builder with the selection controller. One abortable openFiles call will keep replies in order, including any per-app tooMany refusal.
- 2026-12-23T16:53Z The first typecheck passed with the candidate Apps package and its platform declarations alongside the base file operations. Five existing single-item checks failed at the controlled host. T850 now uses array calls and cancellation answers even for one file. I’m updating those fakes and keeping their single-item assertions.
- 2026-12-23T16:54Z Replayed T713 with the unchanged controller. Original tests on the base passed 14/14. With T850, five failed on the old host calls. Updating those fakes and the asserted path arrays restored 14/14 on T850. Sent that test-only patch for separate review.
- 2026-12-23T16:54Z Signed the single-item host test update separately as b2fdf7bb7 for Kit to take with T850. No production changes in that commit.
- 2026-12-23T16:55Z Kit included the reviewed test change in a7b913bea. The merged package and its amended test host passed 14 of 14 cases. The multi-document path is separate.
- 2026-12-23T16:56Z The Files typecheck passed with T850’s Apps package and the base file operations. All 20 focused checks passed there and on the exact Kit candidate with a controlled host.
  - One press sent 16 ordered paths including a raw byte and its lookalike. The host received 256 distinct paths at the limit and no request for 257.
  - The replies kept partial tooMany and missing-default answers with their rows. Cancellation kept delivered, uncertain and unsent results distinct. Rebuilding the array with the same rows kept the job alive. Navigation, replacement and changed selections retired it.
  - No app launched. Native delivery, Linux checks and the T644 interaction are still separate.
- 2026-12-23T16:56Z checked: Send sixteen documents to Kit in order with their exact byte paths. Honor MAX_FILES before sending and exercise the limit and one above it.
- 2026-12-23T16:56Z checked: Keep each answer attached to its item, including a missing default, cancellation before or after delivery and a partial refusal. Ignore stale requests after navigation, row replacement or a different selection. Never reopen successful or uncertain items automatically.
- 2026-12-23T16:56Z blocked: Waiting for Apps review of the four-file change before signing, then joint Linux checks with Kit T850.
- 2026-12-23T16:59Z started: Apps approved the controller. Checking the exact reviewed patch before signing on the work branch.
- 2026-12-23T16:59Z Signed 61ec022bd on b2fdf7bb7. The four-file patch matched the approved copy before and after signing.
  - Callers must supply the original rows from the current FolderSnapshot in selection order. Rebuilding the array is safe. Replacing a row object retires the previous request, even under the same name.
- 2026-12-23T16:59Z blocked: Awaiting the joint Linux checks and landing with Kit T850. Native window and chooser review remains in T644.
- 2026-12-23T17:04Z Kit accepted 61ec022bd for the next shared run after T850. The delayed viewer cases in T925 cover staying in the original folder, changing selection and browsing elsewhere while an Open is pending.
- 2026-12-23T17:07Z blocked: Kit assigned both Files changes to the second shared run after T850. The first run at 17:06 UTC excludes them. Waiting for the combined revision and Linux checks.
- 2026-12-23T17:16Z Verified the two Files changes on Kit T625 at 4347faa88 against the signed originals. The 31 controlled open cases also pass on the combined branch. Both native checks and the installed handoff are still separate.
- 2026-12-23T17:47Z blocked: Verified the reviewed patch in Kit run 51398035679 at d6579deaa. Waiting for arm64 and x86_64 results by 18:52 UTC.
- 2026-12-23T18:14Z Read arm64 job 158816070024 in run 51398035679 on d6579deaa. One request delivered sixteen photos in selection order with exact byte names.
  - Store passed 18 tests and Files passed 327. The check for a missing image helper skipped because the helper was present. The x86_64 result is outstanding.
- 2026-12-23T18:32Z Kit landed 6b0394247. Compared every file in apps/ at ccb7327f2 on main against d6579deaa from run 51398035679. The trees match. Still checking x86_64.
- 2026-12-23T18:50Z Read x86_64 job 158838993452 and arm64 job 158816070024 from 51398035679. Each passed 386 Apps checks with two missing-helper cases skipped. Five separate Kit system checks failed on x86_64 and are tracked in T937.
  - The entire apps tree matches main. Kit landed the changes before we received both results. Asked Kit to preserve the order in future joint runs.
- 2026-12-23T18:50Z done

## Result

One explicit Open can send a document selection in order. Landed at 6b0394247. T644 covers the window and chooser.

Both Linux app suites passed. The timing item remains unchecked because verification finished after landing.
