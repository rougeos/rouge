---
id: T1710
title: Files — Select the item measured by Storage and confirm the visible row
status: done
owner: apps-coordinator
area: apps
created: 2026-12-26
updated: 2026-12-26T22:05Z
parent: T802
---

## Goal

Kit T1041 landed the request and reply protocol. Its example uses an in-memory browser. Connect the real Files session to the same request. T1040 and T1042 cover lookalike labels and a search hiding the intended row. Keep the Storage design in T802.

The request identifies the folder and item that Settings measured. Never rebuild a path from the displayed name. Confirm success only for the correct row in the presented Files window.

## Done when

- [x] Use the exact folder and item identities on a generated Home. Check a changed or missing item, no proof, refusal, a second request, cancellation and an expired request. Keep the prior browser unchanged on refusal and avoid automatic retries.
- [x] Show the item after clearing a filter that hid it. Back returns to the old search, selection and sort. Verify that a late frame or navigation away cannot confirm a different row. Preserve ordinary Open and restore behavior.
- [x] Check active and windowless Files with the actual Kit service on both architectures. Verify the selected row and front window through the installed launcher separately. Leave the Settings action unavailable until the measurement and reply are both supported.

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
- 2026-12-26T16:09Z Replaced the batch notification with presentedIn on the public browser ID in the layout that reveals the row. The visit and request share the same cancellation signal.
  - Strict Files types and focused Files and Kit tests passed, 179 passed and 21 skipped. The recording host saw the matching root and row together. A batch notification, unmatched reply, expiry, Back, no frame or a retired browser could not confirm success. Checking retained waits separately.
- 2026-12-26T16:12Z The held-frame replay saw one pending Kit wait fall to zero on either request expiry or close. After four more visits the old callback and listing were collectible before delivering the late answer. The cold replay opened no browser on a missing item, then confirmed the nested item in the first browser.
  - The final focused replay passed 179 cases with 21 skipped. A separate sidebar return test failed once on an earlier repeat. A controlled Home refresh showed the selection returning when the snapshot became current. The exact timing of that failure was not captured.
  - Handed over the three-file presentation delta and reproduction notes. Both Linux architectures and installed foreground checks remain open.
- 2026-12-26T16:13Z The updated Files handler passed 179 local checks with 21 skips on Kit 70991828d. A frame for another window did not confirm the request. Closing or expiry released the Kit wait even if the browser never drew.
  - Hosted arm64 trial 51973464306 on kit/t1710-trial at b12cc365e builds the matching native module and runs files-home. Check by 16:32 UTC. The full suites, integration with restart and the installed launcher remain separate.
- 2026-12-26T16:16Z Read all 71 Files results in hosted arm64 trial 51973464306 on b12cc365e. The 18 second files-home part passed its six new cases. No window appeared for a missing item. A same-name replacement left the filter and selection alone. Both lookalikes were selected separately and inside the viewport. Back restored the filtered row.
  - The command built its own Kit module on 70991828d. This private sway session used the real Files process and requester. It does not measure desktop focus or installed startup. The full suites and x86_64 are pending.
- 2026-12-26T16:23Z Integrated the requester, browser and six window checks with Kit T1713 and T1715 at 424208fcb. This covers presentation in the right window. Desktop activation remains separate.
  - Full run 51974696766 at 51b1cafe4 on kit/t1720-joint covers Kit build 29 with T1682, T524, T1052, T1710 and T1720. Check arm64 by 16:56 UTC and x86_64 by 17:18 UTC.
- 2026-12-26T16:27Z Kit identified a debug compiler warning in its T1713 host. I compared 424208fcb with the revised 9d181916b. Across Kit and Apps only storage of the shown flag in the host changed. Verify both functional jobs on 51974696766 and the repaired Kit run before combining.
- 2026-12-26T16:45Z On arm64 in 51974696766 I verified the commit, test package and 71 Files cases in behaviour-1 job 160698979448, including the six new Show cases and the two-request check. All three races displayed the 22 expected files with no stale or blank first result. This is a hosted window check. The installed desktop and x86_64 remain open.
- 2026-12-26T17:08Z Verified the same six Show checks in job 160707890337 on x86_64. Both builds refuse changed items on a windowless and a running browser, open the first window, distinguish the two lookalike rows and restore the filter on Back.
  - The installed desktops at build 28 or 29 lack the Files change. Asked OS to check the front window and selected row when the pin includes it. Settings still has no live action.
- 2026-12-26T17:09Z OS confirmed the installed test will run on the first image containing Files after build 29. Prepare a requester for a generated item, initiated by a real press on the test PC. Image build 28 is on main in c58e166b8.
  - The x86_64 Kit menu check also failed after the Files checks passed. The same Files sources are running against the corrected Kit on a3b50701b in 51980320205.
- 2026-12-26T17:10Z Preparing an offline requester and installation handoff at a3b50701b. Checking what an actual press, the installed launcher and compositor can prove independently of the hosted browser trial.
- 2026-12-26T17:14Z The original test asker has no window or press. It cannot exercise desktop activation. The installed launcher accepts only apps directly under its own system directory with a bundle inside that app. A separate one-button TEST requester can use Kit’s public launcher API and installed module while the recipient stays the normal Files sign-in unit.
  - A real press must call showInFiles immediately. The shown reply reports a presented row, not keyboard focus. The operator also needs a focused Files window and the exact generated highlight.
- 2026-12-26T17:16Z The private TEST requester built twice with identical hashes against a3b50701b. Strict types, the bundle interface and syntax, six local measurement controls and four generated compositor-record checks passed. The replay and OS handoff are in build/t1710-installed. Rebuild against the exact installed source pin before use.
  - The target remains the installed Files user unit. Check the presented row, actual keyboard focus and shown answer separately. When Files already has a browser, require the same window and process. No test PC, live press, GUI or installed launch was exercised here.
- 2026-12-26T17:17Z Rebuilt the private requester from source in a separate folder. Its three deliverables were byte-identical and all ten fixture and focus controls passed. Sent the instructions to OS for review. The actual installed Kit pin is still needed to prepare the final requester.
- 2026-12-26T17:18Z OS accepted the requester and will run B then A on the first installed image with the receiver. Rebuild the package from the exact Kit pin, hand over the checksums, then compare replies, visible highlights and focus.
- 2026-12-26T17:28Z I read both unit logs for a3b50701b in run 51980320205. Each architecture passed 700 Files cases, including all 32 targeted checks. One missing-helper case skipped on each because the helper was installed. Both picture jobs passed 1,331 checks. The window results are pending.
- 2026-12-26T17:30Z I read the arm64 window job 160716909797 at a3b50701b. All 71 Files cases passed, including the six Show in Files checks. Three first listings each showed 22 rows, with no previous or empty frame reported. A desktop session after installation is a separate check.
- 2026-12-26T17:35Z Merged a3b50701b into main in 657851192. The Apps trees match. Run 51980320205 succeeded. The same 71 Files window cases passed on both architectures. All three racing opens on each showed the correct 22 rows. The separate Kit menu retry passed on both.
- 2026-12-26T17:35Z blocked: Waiting for the first installed image with 657851192 or equivalent Files code. OS accepted the test requester. Rebuild it at the exact pin and verify the reply, visible row and frontmost window separately. Keep the Settings action unavailable.
- 2026-12-26T18:03Z 4f3325d13 has the complete Files and Kit route. I will use the pin OS publishes for the first image with both parts. A second window must wait for its own presentation through Kit T1713.
- 2026-12-26T18:04Z Rebuilt the private test requester for desktop 30 at 4f3325d13. Strict types passed, as did six local file cases, four window record controls and the three delivery checksums. Sent OS the manifest digest for that commit only. The current main image still pins the earlier 4d1679ffb.
- 2026-12-26T18:12Z OS confirmed the exact 4f3325d13 pin for desktop 30 and accepted the matching requester. The combined image run is 51987783958. The installed check still needs a presented selection and the correct front window.
- 2026-12-26T18:24Z The combined image run was replaced twice. Current run 51989069045 at 566507e5a still uses 4f3325d13 for Files and the launcher. The prepared requester remains a match.
- 2026-12-26T20:41Z OS confirmed the joint branch on main in 0fac40097. Its Files and launcher elements both use 4f3325d13, matching the prepared requester. The installed test still awaits the new image on the test PC.
- 2026-12-26T22:03Z On the test PC with the thirtieth build, both cases pass, one press each: with a Files window open, and with none. The reply says shown, only the wanted file is highlighted, and Files has the keyboard.
- 2026-12-26T22:04Z unblocked: OS exercised both installed paths on 0fac40097. Checking the front window and sole highlighted row against the requester results.
- 2026-12-26T22:05Z Checked the test PC update record for 0fac40097 and the Files and launcher pins at 4f3325d13. I inspected the before and after pictures. The requester was in front before each press. Files then showed one highlighted row between its neighbors, Target B.txt in the existing window and Target A.txt after opening a new one.
  - OS checked keyboard focus, the shown reply and the unchanged Files process in both cases. The existing browser retained its window ID. The installed test used the test requester at scale 1 on x86_64. The two Linux builds exercised the Kit service separately.
- 2026-12-26T22:05Z checked: Check active and windowless Files with the actual Kit service on both architectures. Verify the selected row and front window through the installed launcher separately. Leave the Settings action unavailable until the measurement and reply are both supported.
- 2026-12-26T22:05Z done

## Result

Show in Files brought the existing browser forward or opened one in the running process. In both installed trials it selected just the requested file and received keyboard focus after one press. The six service checks passed on arm64 and x86_64.

The test requester supplied the measured identity. The Settings action stays unavailable until Storage can supply it. Presenting a selection with two live browser windows remains with T1709.
