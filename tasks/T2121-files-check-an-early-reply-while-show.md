---
id: T2121
title: Files — Check an early reply while Show waits for an unwatched folder
status: done
owner: apps-coordinator
area: apps
created: 2026-12-27
updated: 2026-12-27T18:48Z
parent: T1920
---

## Goal

During the List review a held read in the unwatched Show check occasionally received an early reply. The original and candidate both showed the failure on the Mac.

Determine which answer arrived and why. Separate test timing from an incorrect response in the app. Keep the rule that a positive answer needs the right item, visit, read and frame.

## Done when

- [x] Reproduce or isolate the cause with controlled timing. Compare the current app and the List candidate and record which answer arrived.
- [x] Show how to check both event orders and a replacement deterministically. Propose a focused correction if needed and preserve the original deadline and guarantees.

## Log

- 2026-12-27T15:57Z started: Tracing the answer to Show while the folder read is still held. Comparing the combined List before and after the first-row change.
- 2026-12-27T15:58Z An injected Home rename notification during the held read reproduced the early reply on both List versions. The reply was unconfirmed with reason noAnswer. The existing Home watch marked the target as changed, so the controller refused to wait on that read.
- 2026-12-27T15:59Z I held the frame acknowledgment until the actual Home watch delivered the setup event. The Mac reported rename for Work-18 after the mount read was held in all three versions. Main, the combined List and the first-row patch all replied unconfirmed, reason noAnswer, with zero waiters. No false confirmation.
- 2026-12-27T15:59Z checked: Reproduce or isolate the cause with controlled timing. Compare the current app and the List candidate and record which answer arrived.
- 2026-12-27T16:00Z On the List branch before the cache change the same browser test also returned noProof at the Readme.txt request after adding New.txt. Its next close assertion uses a window that the earlier step never retired. Check both requests with controlled parent notifications.
- 2026-12-27T16:02Z On both List versions a controlled Home rename for Study just before navigation left the visit at Home. A rename for New.txt during selection validation reproduced unconfirmed with reason noProof for Readme.txt. With parent notifications held from startup the existing checks passed on all three versions.
- 2026-12-27T16:03Z I inspected the actual parent rename trace and replayed all 11 table checks plus the first-row case on the proposed List. The signed fixture commit 8cb69e828 preserves every assertion and applies cleanly with T2076. Sent it to Kit for build 43.
- 2026-12-27T16:03Z The earlier List before the shared cache also reproduced noProof. Holding watcher notifications from browser startup passed all four browser checks on that version and main, plus three runs each before and after T2118.
  - The stable item confirmed in either read and frame order. Replacement, cancellation and a hidden frame all stayed unconfirmed. A Home notification just after joining the read let the unchanged item confirm only after release.
  - Proposed a test-only correction. Real directory reads, assertions, deadline and app code are unchanged. These were headless Mac checks with a recording host.
- 2026-12-27T16:03Z checked: Show how to check both event orders and a replacement deterministically. Propose a focused correction if needed and preserve the original deadline and guarantees.
- 2026-12-27T16:03Z assigned: apps-coordinator
- 2026-12-27T16:03Z blocked: The fixture passed locally. Waiting for the combined Kit run and landing of 8cb69e828.
- 2026-12-27T16:06Z A single replay from the signed branch at 8cb69e828 passed strict Files types, the new opening case, all 11 table checks, nine folder reading checks and 24 launch checks. No skips.
- 2026-12-27T16:16Z Kit accepted 8cb69e828 for build 43 alongside the two List changes. Both Linux results remain open.
- 2026-12-27T18:48Z unblocked
- 2026-12-27T18:48Z Verified 598a08a8c on main and the two unit logs in 52149312574. Both ran and passed the unwatched Show case. The folder must still pass its mount read and frame check.
- 2026-12-27T18:48Z done

## Result

The Show test now controls both event orders without letting earlier setup notifications answer the request. Landed as 598a08a8c. Both Linux jobs passed.
