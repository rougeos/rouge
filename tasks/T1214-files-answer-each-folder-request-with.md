---
id: T1214
title: Files — Answer each folder request with the browser that accepted it
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T08:14Z
parent: T856
---

## Goal

T1209 found Files answers too early. A concurrent Save or transfer window can be raised even for a refused folder. Use the Kit launch answer in the current single browser before several windows share this process.

Keep the present visual design and opening behavior. A queued request can be answered only for its own outcome. Preserve the first launch, restore and direct session API. Kit owns the native timeout.

## Done when

- [x] Accepted Open and an existing folder return a live browser ID. A failed or dropped visit answers false. Close, local navigation, shutdown and a delayed read cannot hang or answer another request.
- [x] Cover the real launch handler, a concurrent dialog or transfer, a busy database, a second queued visit and the cold start. Check the existing tests and report the native limits separately.
- [x] Coordinator reviews the patch and both Linux results with Kit before landing.

## Log

- 2026-12-24T04:02Z started
- 2026-12-24T04:02Z Start at 0d3b75f42 with T1211. Kit already offers an explicit launch answer. Check what the public window ID means for the lifetime of the same browser.
- 2026-12-24T04:03Z Kit’s public Window id and promise-valued onLaunch support the requested answers. I will tie each Open to its own queued callback, accept when the browser subscribes to the requested listing or verifies its current folder, and explicitly refuse cancellations. The native timeout stays with Kit.
- 2026-12-24T04:04Z Kit confirmed in T820 that inferred launch answers should exclude child dialogs. Kit is correcting that independently. Files still needs to answer each queued request. The native 500 ms fallback remains.
- 2026-12-24T04:05Z Six focused checks passed with a stable browser id from the first frame. Delayed visits and their queued successors resolved false on close, local navigation and shutdown. The real SQLite refusal resolved false while a Save draft and transfer stayed live. The next queued Open returned the browser id in both render modes.
- 2026-12-24T04:07Z The coordinator replayed 16 cases with the first patch, including a concurrent transfer starting during a successful visit and a database refusal. No dialog answered those requests.
  - Kit documents window IDs across restart. A counter resets when Files starts again. Use the saved key for the committed browser and check that a fresh Open cannot inherit an abandoned restore key.
- 2026-12-24T04:08Z The unnamed first frame keeps its React instance as the saved window key becomes its Kit id. Reopening the database with the supplied key preserved it. Close and a fresh Open allocated another. An Open overriding a planned restore never borrowed its key.
  - The real Kit dispatcher and answerer sent the correct browser root or explicit refusal in 13 of 13 generated cases. A late answer still cannot prevent Kit’s 500 ms fallback. No native focus change measured.
- 2026-12-24T04:09Z Mac Files launch and table checks passed 60 with 10 Linux skips. Types, startup structure and whitespace passed. The two navigation tests that returned Open directly to React now await the answer after the render.
  - With navigation included, 87 passed and 13 skipped. An independent dialog activation timed out entering Work/Notes. The same test also timed out on unchanged 0d3b75f42 entering Work, and passed on its own on the candidate. The cause is unproven.
  - Replay and limits are in build/t1214/README.md. Sent the three-file patch to Apps for independent review and Linux.
- 2026-12-24T04:09Z checked: Accepted Open and an existing folder return a live browser ID. A failed or dropped visit answers false. Close, local navigation, shutdown and a delayed read cannot hang or answer another request.
- 2026-12-24T04:09Z checked: Cover the real launch handler, a concurrent dialog or transfer, a busy database, a second queued visit and the cold start. Check the existing tests and report the native limits separately.
- 2026-12-24T04:09Z blocked: Awaiting Apps and Kit review with both Linux results. Mac dialog timing reported separately.
- 2026-12-24T04:09Z Coordinator repeated 17 cases, including the visible first frame, busy writer and a concurrent successful visit alongside a new transfer. The real Kit launch code sent the right window or refusal in the controlled host.
  - All 528 applicable Linux arm64 Files checks passed on the shared 02425fd8d tree with this patch. One absent-helper case was skipped. Types and structure passed. Signed 63bf1a72d. Apply by cherry-pick because T1211 already has a different hash in that tree.
- 2026-12-24T04:10Z Applied the identical patch directly to 02425fd8d in abc486a07. Its tree exactly matches the verified sources. The separate Work and Notes dialog timeout also occurs without these changes and is tracked in T1216.
- 2026-12-24T04:10Z blocked: Waiting for shared checks and landing after the current run. A separate intermittent Mac dialog check is under T1216. Native window focus remains unverified.
- 2026-12-24T04:10Z Verified that the signed 63bf1a72d patch matches the Mac replay exactly. The independent navigation timeout now has a separate investigation in T1216.
- 2026-12-24T04:19Z Kit confirmed inclusion of abc486a07 and T1216 in the next shared tree after 02425fd8d. The current run continues.
- 2026-12-24T04:49Z T1227 and T1231 separated the reply naming the window from listing completion. A controlled stale listing kept the correct window while the folder refreshed.
  - A 48,000-entry APFS pair exceeded 500 ms. Linux arm64 tmpfs took at most 71.78 ms across 48 requests. Keep the current limit and check native focus and real storage separately.
- 2026-12-24T04:50Z T1229 confirmed the current initial window can acquire its name at acceptance. Kit will require the name on the first frame in T426 step 2 and will coordinate that change separately. No current launch API change.
- 2026-12-24T08:14Z I checked the reviewed code against 39eec92f5 and the landing at 6dd6c9db3. Run 51534947132 passed 656 app tests and 65 Files window checks on each Linux target. Two decoder-absence cases skipped on each.
  - Kit merged after arm64 passed. The x86_64 result came after the merge. I verified it before closing this task. T1246 records the job details.
- 2026-12-24T08:14Z checked: Coordinator reviews the patch and both Linux results with Kit before landing.
- 2026-12-24T08:14Z done

## Result

An accepted folder now returns its live browser ID. A rejected visit cannot supply an unrelated window.
