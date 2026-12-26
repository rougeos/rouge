---
id: T1710
title: Files — Select the item measured by Storage and confirm the visible row
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-26
updated: 2026-12-26T16:06Z
parent: T802
---

## Goal

Kit T1041 landed the request and reply protocol. Its example uses an in-memory browser. Connect the real Files session to the same request. T1040 and T1042 cover lookalike labels and a search hiding the intended row. Keep the Storage design in T802.

The request identifies the folder and item that Settings measured. Never rebuild a path from the displayed name. Confirm success only for the correct row in the presented Files window.

## Done when

- [x] Use the exact folder and item identities on a generated Home. Check a changed or missing item, no proof, refusal, a second request, cancellation and an expired request. Keep the prior browser unchanged on refusal and avoid automatic retries.
- [x] Show the item after clearing a filter that hid it. Back returns to the old search, selection and sort. Verify that a late frame or navigation away cannot confirm a different row. Preserve ordinary Open and restore behavior.
- [ ] Check active and windowless Files with the actual Kit service on both architectures. Verify the selected row and front window through the installed launcher separately. Leave the Settings action unavailable until the measurement and reply are both supported.

## Log

- 2026-12-26T15:32Z started: Tracing the Kit request, presented-frame contract, Files identity checks and navigation before integrating the service.
- 2026-12-26T15:35Z Confirmed the T1041 example opens a second window only after replying. With two windows in one commit, the first window to draw can answer for the batch. Kit T1713 covers that case before T1709. Work here is on the existing single browser.
- 2026-12-26T15:37Z Table.reveal with a changed contentKey asks for the row in that same frame, including a row already selected. onRowsInView may include two invisible rows, so it cannot confirm success. I will request a presentation notification in the matching layout and recheck the visit and listing. Kit currently confirms the first changed window in a batch. Files renders just one browser.
- 2026-12-26T15:44Z First mounted pass with the actual Kit JS service and a recording host. A filtered-out row was revealed in the notified commit, the saved selection used the single identity read, and Back recovered the filtered selection. A second request, loss of the press, expiry, leaving and closing did not confirm the old frame.
  - Strict Files types passed. The four focused suites passed 145 cases, with 21 skipped. Adding the interrupted-read and stale-listing controls before handoff.
- 2026-12-26T15:50Z An independent cold windowless replay entered no browser for a missing item. The next request opened the nested folder with one matching identity read, and answered only for its reveal. A held identity read released the temporary listing subscription on expiration. Descending sort, filtered selection and Back passed.
  - T1684 ad101cd74 has a clean three-way source merge, with an overlap only in the mounted browser test setup. Preserve its restore launch, injecting the new service and identity recorder there. The new Linux byte-name case still needs Linux.
- 2026-12-26T15:53Z A dropped presentation after expiry or close retained the Files callback and retired listing in the first draft. Racing the frame with the request ending released both before the late event. Kit retains its own waiter until presentation. The diagnostic controlled watch events, replaced the listing and forced collection after four more visits.
  - Strict types and four focused suites passed 147 cases, 21 skipped. The cold windowless replay also passed. The service ran through the actual Kit JS binding to a recording host. Linux byte filenames, both native architectures, the installed launcher and front window remain unverified. The review patch is ready.
- 2026-12-26T15:53Z checked: Use the exact folder and item identities on a generated Home. Check a changed or missing item, no proof, refusal, a second request, cancellation and an expired request. Keep the prior browser unchanged on refusal and avoid automatic retries.
- 2026-12-26T15:53Z checked: Show the item after clearing a filter that hid it. Back returns to the old search, selection and sort. Verify that a late frame or navigation away cannot confirm a different row. Preserve ordinary Open and restore behavior.
- 2026-12-26T15:54Z Reviewed the service, navigation and missing-frame cases in the single-browser patch. When the presentation event never arrived, the earlier callback held the previous listing across four requests. Ending the wait with the request released that listing on expiry and on close. The older Kit waiter remains until presentation. Use T1713 to release that too.
- 2026-12-26T15:56Z Independently merged the candidate with the pending Files changes, T1684, Kit’s launch and presentation interfaces and the single-process SQLite change. Kept the restored browser in the recording test and supplied the identity and service fixtures.
  - Strict types passed. The full Files suite on the Mac passed 604 cases and skipped 96. This tried the existing batch notification, with T1713 available but unused. Preparing the shipped bundle check in a headless Linux session.
- 2026-12-26T15:56Z Preparing a separate Linux check with the shipped Files bundle, the Kit request fixture and a generated Home. The check will inspect visible selection without reading live SQLite. Linux execution remains with the coordinator.
- 2026-12-26T15:59Z Both patches apply cleanly on 38a9714b8. The files-home check already builds the shipped bundle and runs in a private sway and session bus.
  - Reusing T1041’s generated account, identity reader and requester. The existing reopen check reads live SQLite. This check uses the selected accessible row and its position in the table.
- 2026-12-26T16:02Z Prepared six files-show cases in apps/files/test/check.py for the existing Linux files-home part. They use a single shipped process, a missing item before its first window, a same-size replacement while filtered, and the exact byte and literal rows below the viewport. Back must recover the filtered selection.
  - The Python source compiled and the Kit fixture imported. A generated offline tree accepted the expected sequence and caught seven faults, including a wrong lookalike and an offscreen selection. The coordinator has the isolated patch.
  - The native Linux checks on both architectures, installed launcher and foreground selection remain unverified.
- 2026-12-26T16:05Z Joining the reviewed single-window change to Kit 70991828d in a separate worktree. The next check must tie the reveal to the correct browser and release the pending Kit waiter on cancellation.
- 2026-12-26T16:06Z Kit has supplied the proposed presentedIn call on 70991828d. Switching the Files trial to ask for the selected browser’s own frame, with cancellation when the request ends. The Linux checks use the real Files bundle with Kit’s existing requester.
