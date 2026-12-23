---
id: T856
title: Files — Keep transfers visible after the last browser closes
status: in-progress
owner: Files transfer design agent
area: apps
created: 2026-12-23
updated: 2026-12-23T16:01Z
blocked: Awaiting Kit 51375569159 at 1fb2b3752 on both Linux targets. Check by 17:06 UTC. The previous run passed the app suites on arm64 but failed in Kit Quick Look before the x86_64 checks.
parent: T797
---

## Goal

T799 keeps the work in Files. On closing the last browser, bring back any collapsed transfers in a dedicated window that cannot be closed while needed. Show a conflict there if the transfer needs a choice. Explicit Quit offers finishing then quitting or stopping safely.

Use the existing queue. Keep the production lifecycle and the generated T797 design distinct.

## Done when

- [x] Show the last-browser close and reopen in the T797 design. Preserve pop-outs and prevent hiding unfinished transfers, including conflicts.
- [ ] Verify the real window lifecycle with Kit, including explicit Quit and a transfer that has committed. Keep one queue and never silently replay interrupted work.

## Log

- 2026-12-23T14:21Z Kit T858 will supply the window close and explicit Quit hooks. Keep the behavior together in Files so the design can be tried separately. OS T859 covers sign-out. On SIGTERM stop safely without opening a late dialog.
- 2026-12-23T14:35Z started: Reviewing six busy transfers in the existing design and rehearsing the last-browser handoff in isolation. Generated data only.
- 2026-12-23T14:37Z On the existing 980 × 600 canvas, six operations plus one conflict request 614 points before the 84 point offset. Collapse also hides pop-outs in the current draft. I am constraining the list, keeping the active choice reachable, and separating collapse from the pop-out state.
  - T858 still owns real close handling. The Kit frame on this branch draws active controls even when no callbacks are attached. Flagged to Kit.
- 2026-12-23T14:42Z Kit up and down buttons now scroll the transfer list. Skip and Keep Both stay in place. Next switches between two conflicts, and Details shows both full names and sizes. The compact sample displays the complete proposed name Trip itinerary 2.pdf.
  - Seven stress states and two additional conflict drawings used the long names from T855. Both themes drew with two pop-outs, the collapsed strip, the last browser closed and explicit Quit. The sample models all three Quit choices and omits speed and remaining time while finishing.
- 2026-12-23T14:42Z Signed design e4f621713 on kit/t797-files-transfers-design. Scoped Files typecheck passed. Copy and move, compact, last browser closed and quit drew offscreen in light and dark. The existing loader and Kit progress control remain local overlays.
  - Close Browser restores collapsed work without dropping pop-outs. Reopen Browser restores the strip. The dedicated window has a lock and ignores close and minimize while needed. The frame still draws its colored lights until T858.
  - The queue, choices and safe stop are simulated. Native lifecycle, committed work and installed checks remain separate. No real transfers, push or workflow.
- 2026-12-23T14:42Z checked: Show the last-browser close and reopen in the T797 design. Preserve pop-outs and prevent hiding unfinished transfers, including conflicts.
- 2026-12-23T14:43Z checked: Show the last-browser close and reopen in the T797 design. Preserve pop-outs and prevent hiding unfinished transfers, including conflicts.
- 2026-12-23T14:43Z blocked: Waiting for Kit T858 to verify native window close and Quit. The design round continues in T797.
- 2026-12-23T14:50Z Read the OS design in T859, spec 34 §5 and the app guide. Through Kit T858, report all active Files transfers in one localized summary while work is unfinished and clear it when idle. Sign-out may proceed immediately. SIGTERM must be safe even if the session gives no time for cleanup. Leave the login service connection to Kit.
- 2026-12-23T14:56Z Read the proposed Kit interface at cc6f4581e. Accepted one public description for the whole queue, including conflicts and finalization. Use only the operation and count. Disable close and minimize on the only remaining progress window. D225 still keeps Quit out of the Files menu. The sample Quit button imitates an external request.
  - SIGTERM has a proposed 200 ms callback. Do not depend on that time to finish cleanup. The ordinary Quit path can await an outcome. Asked Kit to avoid a gap between closing the last browser and restoring the dedicated view as required by D524.
- 2026-12-23T14:58Z OS agreed in #6523 to the uninterrupted handoff in Kit T858. The system unit allows our apps five seconds on termination, distinct from Kit’s proposed 200 ms callback. Neither is a transfer completion guarantee.
- 2026-12-23T15:14Z unblocked
- 2026-12-23T15:14Z Starting the independent Quit and termination work on the existing queue. Generated requests and controlled host callbacks only. Keeping the registered design, native windows and recovery policy separate.
- 2026-12-23T15:16Z The existing cancel path can schedule another job when retiring a waiting transfer. A late name conflict can also keep a stopped queue busy.
  - I am closing dispatch before any stop callback and checking both races. Kit T858 at 82a92531a defines the Quit calls in the proposal only, so the checks use a controlled host.
- 2026-12-23T15:19Z Four new host cases first failed against the previous queue. All 18 queue cases and the Files typecheck now pass with generated requests.
  - The stop callback rejected a new request, canceled a waiting item and an existing conflict, kept the committed move and retired the aborted conflict. Termination signaled both active jobs before returning.
  - The 6cf86df4b caller also needs to report a declined enqueue as canceled after its identity read. I am checking that integration separately.
- 2026-12-23T15:21Z Local signed queue commit fb4b46b49. The host-unavailable test first failed before dispatch, then all 21 queue checks and the Files typecheck passed. Failed notifications no longer interrupt the queue. Public summaries use only a translated operation and count.
  - Checking delayed admission against the separate transfer producer at 6cf86df4b with the Kit filesystem package at c2f135484.
- 2026-12-23T15:23Z Signed local integration 19cdaedfa merges fb4b46b49 with 6cf86df4b. A delayed identity read first yielded queued with no ID after Finish, Stop or termination. All three now return canceled. Cancel Quit still permits one new transfer.
  - The merged Files typecheck and 25 controlled checks passed using the c2f135484 filesystem and React packages. Four of those checks used a stand-in for Linux pins on macOS. The committed Linux case skipped here.
  - The real T858 calls and handoff between windows, native transfer checks and T881 remain separate. No live transfer, sign-out or recovery data.
- 2026-12-23T15:23Z blocked: Waiting for Apps review and Kit T858 before integrating real window and Quit behavior. The new delayed-start check still needs Linux.
- 2026-12-23T15:25Z Reviewed and published 19cdaedfa for Kit’s next shared check. It includes 6cf86df4b and the fix for a transfer still preparing when Quit takes effect. No windows have changed.
- 2026-12-23T15:25Z blocked: The Linux delayed-start test needs 19cdaedfa. Actual window handover and Quit still depend on Kit T858.
- 2026-12-23T15:30Z Kit confirmed 19cdaedfa for the next joint run. T858 has verified disabled window controls on a hosted Mac. Its last-window and Quit work is a separate step.
- 2026-12-23T15:34Z blocked: Kit shared run 51369992705 at 5dfa68d00 started at 15:32 UTC. Check the app results for both Linux architectures by 16:39 UTC.
- 2026-12-23T16:01Z blocked: Awaiting Kit 51375569159 at 1fb2b3752 on both Linux targets. Check by 17:06 UTC. The previous run passed the app suites on arm64 but failed in Kit Quick Look before the x86_64 checks.
- 2026-12-23T16:01Z Read arm64 job 158718522990 on 5dfa68d00. Files passed 275, Preview 26, Settings 14, Store 6 and Task Manager 1. Files and Preview each skipped one helper case. The shared job failed in the Kit Quick Look file close test. Kit owns the correction. The next shared run includes the same Apps changes plus both branch fields in T885.
