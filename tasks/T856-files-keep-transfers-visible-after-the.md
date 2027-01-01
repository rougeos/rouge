---
id: T856
title: Files — Keep transfers visible after the last browser closes
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-23
updated: 2027-01-01T15:02Z
blocked: Waiting for an installed session with the Files transfer window. Exercise explicit Quit and sign-out while a transfer commits and a move awaits a decision.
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
- 2026-12-23T16:28Z unblocked
- 2026-12-23T16:28Z Kit T858 now has a public candidate in d33291277. Check the existing transfer host against that candidate in isolation while the design is open. The shared arm64 Files suite passed on 1fb2b3752. Quick Look in Kit failed again before x86_64.
- 2026-12-23T16:28Z Compared T858 d33291277 and 6347986a2. The public signatures fit TransferHost. Today FolderCache creates the queue without a host, close does not end it, and the last browser renders null. Rehearsing the lifecycle connection in isolation with a controlled backend and generated work.
- 2026-12-23T16:31Z The public surface accepts the queue directly with onClosing registered once. Strict checking of the cache also needs the joint T800 filesystem package and matching react/platform types. The T858 branch alone predates those changes.
  - With a controlled Kit backend, a pending admission after end made no start. Conflicts retained one summary and Finish waited for Keep Both. Stop preserved two already committed operations. A thrown Quit allowed new work without replay. A thrown initial summary was not retried while the count stayed the same. This is a fault-injection result only.
- 2026-12-23T16:32Z All 21 queue tests passed. Retrying the same summary directly through Kit after a thrown call sent no second request. A failed clear left the old backend summary, but a delayed Quit still ended the app. The coordinator has asked Kit whether this can happen on a live host.
  - Use one process queue, end admission on process shutdown and preserve the separate terminal result of each job. Both explicit browser close and a refused Open with no active browser can reach dismiss. While work or a conflict remains, replace the browser in that same commit with a differently keyed window that cannot close or minimize.
  - Only generated admissions and a controlled backend were exercised. No live filesystem operation, native sign-out, window, visual verification or production change.
- 2026-12-23T16:32Z blocked: Waiting for T858 and T820, real window integration after T797 design review, and both Linux results from joint Kit run 51380399829.
- 2026-12-23T16:32Z unblocked
- 2026-12-23T16:32Z Kit confirmed that the real T858 host cannot throw a one-time failure in this call. It now remembers only successful sends, so the controller can retry the same summary in a controlled session. Match the two implementations without adding a timer or repeating a transfer.
- 2026-12-23T16:33Z The injected notification failure requires a mismatched native module in practice. No retry loop. Match Kit’s updated ordering when connecting the host. Window presentation and exit behavior remain separate.
- 2026-12-23T16:33Z blocked: Waiting for T858 and T820, design approval in T797 and both Linux results in 51380399829 by 17:28 UTC. Apply the notification ordering change with the host connection.
- 2026-12-23T16:42Z The shared API budget was exhausted at about 16:40 UTC. Apps received a refusal at 16:41. Kit will report the current run after the 16:49:33 reset so that we avoid duplicate polling. The final results remain unknown.
- 2026-12-23T16:54Z Queue quit handling landed in dc456757c. The arm64 Files suite in 51380399829 passed 279 tests and skipped the no-helper check. The x86_64 run started. T917 will close queue admission on session end. Native transfer windows still require T820 and T858.
- 2026-12-23T17:23Z Checked the two unit logs from 51380399829 at 2b074cd70 against the Apps files on main. The five app suites passed 326 checks per Linux target. Two checks for a missing decoder skipped because it was present.
  - The x86_64 job failed in the separate Kit app-name monitor. Kit confirmed the five-second delay is tracked in T937.
- 2026-12-23T17:23Z blocked: The queue checks passed. Waiting for T858 and T820, the T797 design review and the actual last-window handoff. Apply the notification ordering change with the host connection.
- 2026-12-23T18:04Z Kit’s T858 application API is on main in 171946f81. A summary must contain no names. T820 still gates real separate windows and the compositor sign-out change has its own review.
- 2026-12-23T18:11Z unblocked
- 2026-12-23T18:11Z Check how the new session teardown and batch admission work together with the landed Kit API. Exercise the real Files entry point and a recording backend. Keep the window design and the eventual host connection separate.
- 2026-12-23T18:12Z started
- 2026-12-23T18:13Z Using d6579deaa in fresh scratch. The closing, launch and unfinished-work JavaScript sources match 171946f81. Files still creates a hostless queue and remembers a summary before sending it. Comparing the original, a connected host and the same connection with successful-send ordering.
- 2026-12-23T18:14Z Reached the actual startup, SQLite window state, Kit launch and closing handlers, Files folder cache and batch queue on Linux arm64. The isolated Kit identity module checked generated files. The screen, native messages and producer outcome remain controlled.
  - Three copies made one pair of identity calls with a peak of two producers. The current process sent no summary. The scratch connection sent 3, 2, 1 and clear. Closing the browser and refusing a later request both rendered null. Reactivation opened a new browser against the same queue with no extra start or announcement.
- 2026-12-23T18:17Z All thirteen isolated startup scenarios gave identical traces in three Linux arm64 runs. Strict Files types passed. Reproduce with bash build/t856-session/prepare and bash build/t856-session/run. The method and limits are in build/t856-session/README.md.
  - Three Quit events at a conflict produced one question. Finish waited for Keep Both and sent one clear then quit. Two real no-replace Linux renames through the test adapter both stayed confirmed after Stop, including the delayed raw-byte destination.
  - Ending during copy or move admission returned staleListing after cache teardown or canceled with an aborted caller. No dispatch, duplicate close, retained subscriptions or open fixture descriptors. The Kit JS work record on termination lives until process exit.
  - Record the summary only after a successful send. The next structural change recovered a forced failed first notification without a transfer replay. A synthetic failed clear can leave an idle Quit question. The real native service and sign-out were not tested.
- 2026-12-23T18:17Z blocked: Waiting for the T797 design and native handoff review. Kit T820 is needed for independent windows and pop-outs. The existing close and refused launch paths still render null.
- 2026-12-23T18:20Z Reviewed the session traces and the two real renames in a generated folder. Stop preserved both committed moves. Three Quit requests at a conflict produced one question. The display and native Quit callback were simulated.
  - After the T797 review, replace the browser with a differently keyed progress window in both dismissal paths when work remains. That uses Kit T858. Only separate simultaneous windows need T820.
- 2026-12-23T20:18Z T1018 confirmed that the sample window sums its own rows. At handoff, preserve the same queue and use combinedRate on the visible group. Keep the full queue rate for the summary and skip zero-byte copies.
- 2026-12-23T20:45Z Kit accepted the T820 interface at 2239a41c4. Keep the queue, speed history and proposed conflict name above all views. Use stable browser and transfer IDs to replace the last browser with the dedicated window in the same commit.
  - The last browser may close while a separate transfer and a chooser remain. Asked Kit to cover this case, including restoring a minimized window. The interface has yet to be built.
- 2026-12-23T20:50Z T1035 found that a copy can enter the queue after the last browser closes. A folder identity read can still be pending when close sees an empty queue. The controlled caller allowed the read to complete, with a chooser still open.
  - Keep the queue observed at the application level during dismissal. In the trial a permanent reader showed the newly admitted work. The production caller and native window handoff remain open.
- 2026-12-23T20:53Z Kit’s T820 proposal covers reopening a browser before the progress window draws. The last browser frame can stay until the replacement browser presents within the original 500 ms. An old progress frame or a dialog frame cannot count as that browser.
  - T1038 follows the queue while there are no browsers. Keep this independent of the visual round.
- 2026-12-23T21:02Z T1038 uses the process queue to tell whether a dedicated window is needed. A single session reader caught late admissions and ignored progress without running an idle clock. Mount it across both empty render paths and pass only live browsers and visible individual transfers. The native display and Quit prompt still need the reviewed design.
- 2026-12-23T21:21Z In the T1053 trial, the first transfer could start after a controlled host accepted explicit Quit. Throwing on the first work announcement still allowed dispatch. A refusal before dispatch prevented it. Kit T1055 covers the missing answer. The actual host timing and installed interaction remain open.
- 2026-12-23T21:31Z T1056 asks before each start, including a retry and Keep Both. An unavailable answer leaves the waiting rows available for manual retry. An explicit refusal prevents new work. A completed move keeps its result. The trial used Kit’s public code with a controlled transport. The real process still needs the T856 connection.
- 2026-12-23T21:39Z Verified the T1056 sources and 24 replay records. Binding the Kit answer stopped late copies and moves after Quit. Without the binding used in this trial, the current startup queue still committed both before the closing notice.
  - If the first announcement throws, the producer returns a queue ID with a failed row and leaves the files alone. Keep that result reachable after a browser close. The real binding and Quit prompt are still required.
- 2026-12-23T21:42Z T1064 reproduced failures that stayed in the queue but lost their visible home after the last browser closed. The affected results include a committed move whose destination changed or could not be checked.
  - Keep these results separate from work that still needs to finish. They must not hold Quit or offer to repeat a committed move. The visible handoff remains with T797.
- 2026-12-23T23:06Z T1096 passed with no extra subscriber watching all jobs. Mount the restored group with the same set of exclusions. A pending name conflict kept the work visible after all copies finished. Resolving it cleared the reason for a dedicated window.
- 2026-12-23T23:30Z T1103 now has the reviewed session binding ready for joint checks. Real transfer commands still require a reachable Quit question even with all browser windows closed. Host and window timing in the trials were controlled.
- 2026-12-24T03:21Z The reviewed T1196 change keeps the selection private until admission. The remaining measured delay is in the progress reader. In one Linux arm64 run the first read of 100,000 items took 111 ms and the next during closing took 71 ms. The overlapping acknowledgment took 229 ms.
  - Keep the last good result visible and preserve conflict and rate semantics when improving that path. The installed handoff still needs T797, Kit and OS.
- 2026-12-24T03:32Z T1201 review confirmed a 57 ms response with the three mounted React hooks, but 285 to 308 ms forcing the same three groups to update synchronously at 100,000 jobs. No tested alternative was reliably faster without a regression.
  - Measure acknowledgment at the native handoff, including a late stop during admission. Keep one shared subscription and avoid asking closed windows to read all canceled rows.
- 2026-12-24T04:01Z T1209 found that Open can answer before the visit is checked. Give each queued request its own answer. Name its live browser on acceptance or a repeat visit, and return false for refusal or cancellation. A transfer must never answer for it.
- 2026-12-24T06:37Z Repeating the T1280 queue trial for Kit T1282. The Files queue differs between the branches. Keeping every queue and Kit input at 44be56b68 except work_line.rs from 3f949cfcb. No change to the design or window checks.
- 2026-12-24T06:38Z Replayed five T1280 cases on Linux arm64 with only Kit’s work_line.rs replaced by 3f949cfcb. New batches requested their entries after 109 ms for the same wording and 107 ms for two items, down from 898 and 900 ms.
  - The short copy previously finished at 445 ms with no line. This time it ran 442 ms and requested an entry after 105 ms. Overlap kept the old entry until the new one arrived. A longer pause gave 110 ms.
  - One worker per case. All 15 active Quit requests reached Files, all five idle requests proceeded, and the controlled peer saw release within 33 µs of clear. Real sign-out and windows remain separate.
- 2026-12-24T06:39Z Replayed on arm64 replacing only the Kit worker with 3f949cfcb. The second request took 102 or 103 ms instead of 898 or 900. The copy that finished in 444 ms appeared after 102 ms. All 15 active Quit probes waited for the question and all five idle ones were accepted.
  - This was a controlled recipient. The last window, actual sign-out and desktop warning remain separate.
- 2026-12-24T07:51Z Kit T1282 is on main. Keep the installed sign-out test with OS T859. The new work delay applies only after the previous entry has cleared. The open transfer design and the quit question are separate.
- 2026-12-24T11:43Z T1420. Keep the transfer reader above the closing browser. The current startFiles removes the rendered tree on close. Share the same visible pop-out IDs for the group and the reason the window is open. Only an explicit close of a result should dismiss the completed rows shown there.
- 2026-12-27T03:46Z D550 limits transfers to one shared window. With a browser, Close collapses the group into its sidebar. With no browser, keep unfinished transfers visible and disable Close. A new transfer joins the current group without restoring it.
- 2026-12-27T03:46Z blocked: Waiting for T797 review before checking the shared transfer window and last browser handoff with the live queue.
- 2026-12-27T20:27Z T2190 reproduced Finish waiting on a conflict that neither reader could display. After a temporary lock one more write of that result restored the action without invoking the operation again.
  - Keep Stop able to record cancellation against the actual claim. The trial used a recording host. The installed check and T797 review remain open.
- 2026-12-27T20:27Z T2191 covers the queue and saved state for this conflict. Review the actual controls after the window design is agreed.
- 2026-12-27T20:35Z T2191 restored the name conflict in both readers when the lock cleared for the second save. The copy count stayed fixed until someone chose Keep Both.
  - A persistent lock can still leave Finish waiting. The local controller check did not exercise the running window or desktop shutdown.
- 2026-12-27T21:23Z T2191 landed in 609d4ebb6. A single delayed write now recovers a conflict after brief contention. Both Linux unit jobs passed with the landed Files sources.
  - If both writes fail, Finish can still wait on a choice neither reader sees. Keep this case in the transfer window review after T797.
- 2026-12-27T21:30Z T2199 confirmed that after two refused conflict writes a fresh Finish on main still cannot show the choice. A private trial saved one live conflict on an explicit Finish after unlock. Two conflicts took two Quit questions.
  - In the window review, cover a lock outlasting Finish and two hidden conflicts together. Keep Cancel Finish and Stop reachable. The trial did not exercise real shutdown or change the queue.
- 2026-12-27T23:50Z T2247 reproduced four cases where the conflict came back after a brief database lock, but the success or failure of its neighbor stayed unknown on reopen. One delayed save per live claim recovered both results with no extra copy.
  - A queued third transfer can miss its initial claim during the same lock. Keep that separate from recovery of completed results.
- 2026-12-27T23:57Z T2249 is with Kit for the joint Linux checks at 77ccc47ff. T2250 showed that opening a slot during the same lock could strand a copy before it starts. Keep recovery of a missed claim separate from saving a completed result.
- 2026-12-27T23:59Z In the T2250 trial, permission and the exact request were checked again before starting an unstarted copy. The original queue lost 32 waiting copies from the live list under one lock. All stayed pending in the database.
  - Review a persistent lock, unavailable media, Stop and the interaction with T2249 before adopting the change. Do not infer permission to run a transfer from a restored row.
- 2026-12-28T00:01Z Include this T2250 case in the transfer window review. Two copies finish 17 ms apart while locked. After release the first result saves, a waiting copy starts and finishes immediately, and Finish quits before the second result saves.
  - The second result is then uncertain even though the copy has finished. Preserve the evidence and never repeat the transfer. Decide how long Finish should wait with the window review.
- 2026-12-28T00:22Z T2255 simulated closing a drive while the queue waited to record the start of a copy. If the database was still locked, Cancel could leave an unstarted row where a canceled answer belonged. Reopening did not run it. Include that distinction in the transfer history review.
- 2026-12-28T00:37Z T2256 reproduced early Quit after Finish even without a third transfer. A successful copy or a failure could stay uncertain when the other transfer finished before the pending answer write. T2258 will retain the host notice while the same scheduled save finishes. The queue still cannot report a definitive result after a second refused write.
- 2026-12-28T00:43Z T2258 at 48aeb8007 passed 87 targeted checks each on Linux arm64 and x86_64. Finish waited for both scheduled answer writes and Cancel Finish saved without quitting. A second refusal still left the outcome uncertain. Test the real desktop host during the transfer window review.
- 2026-12-28T00:57Z T2259 keeps a waiting copy visible through one 100 ms delay if the database is locked before the claim update. Both Linux trials passed 89 checks.
  - With the real window, check Finish and Stop while another copy is waiting. Keep a second lock visible as an unstarted request.
- 2026-12-28T01:08Z T2249 landed in 2b427e687. The Files sources match both Linux unit jobs in 52196525433. Finish, waiting copies and individual cancellations follow separately.
- 2026-12-28T01:18Z T2265 found that Kit protects a write in progress. A refusal returns Files to idle until the scheduled save. External session end can cancel that save even with the proposed Finish fix.
  - Check real session exit with disposable files. After login inspect both the destination and the saved result, and confirm Files starts no transfer.
- 2026-12-28T01:20Z The T2265 coordinator replay has now run at normal memory pressure. It reproduced the difference between Finish and external shutdown with zero restarted transfers across 20 fresh opens.
- 2026-12-28T03:10Z T2258 and T2259 landed at 32df31c7e and 497e0468e. T2262 at a9276989f also covers cancellation during the wait. Kit run 52210602832 passed with this Files tree on both Linux architectures and macOS.
  - Check Finish with a pending result and the last browser closing in the installed app. External shutdown still needs a separate trial.
- 2026-12-28T03:32Z The fifteenth image adds a session end request to apps. Its desktop 45 Files queue stops at 609d4ebb6. Check Finish and external shutdown on an image that also includes T2258, T2259 and T2262.
- 2026-12-28T06:07Z The sixteenth base merge 8277486f4 gives apps time to finish writes during restart. Its desktop 47 still predates T2258, T2259 and T2262. Verified that desktop 49 at daccc5323 includes all three.
  - On an image with those fixes, compare Finish with an external restart during the wait to save. Check the destination and saved result after sign-in and confirm the transfer does not restart.
- 2026-12-30T03:17Z D566 refines the last-window check after T797 approval. A confirmed success stays briefly at the same height, then disappears. Close the transfer window only when no row remains, even if the browser has closed.
  - Check that a stopped copy, a warning or an unanswered conflict stays visible beside a successful copy as it clears. Removing the row must leave the saved result and destination alone. The delay in the preview is provisional.
- 2026-12-30T11:49Z unblocked: The owner approved T797. The local window and sidebar passed last-browser checks on a recording host. Reviewing the database retry in T2781 next, before the native lifecycle trial.
- 2026-12-30T11:49Z T2781 can roll a transaction back and invoke it a second time after a full disk report. TransferRequests.claim sets a local attempted flag before the database update and starts no file work in the transaction. Checking one failed commit, the retry and a second writer on generated files.
- 2026-12-30T11:50Z Ten local checks passed using the Files queue on main, Kit LiveDb e8398000ee and real SQLite. I injected a disk-full error just before commit while adding, claiming or recording the result of a Copy or Move. Each successful retry produced one saved result. A second connection saw the claim before the controlled producer ran, once.
  - Two refusals or a real lock from the second writer after rollback left a single pending row and no producer calls, even past the 100 ms delay. This exercises the retry logic without filling a real disk or transferring a user file.
- 2026-12-30T11:50Z blocked: The approved transfer window is integrated locally. The native last-browser, Quit and session-end checks need the T797 launcher and an installed build with T2779.
- 2026-12-30T15:47Z assigned: apps-coordinator
- 2026-12-30T15:47Z T2779 is on main and the Files bundle with transfer commands is on b82ccd1fc3. T797 is preparing the Linux window trial. Check that closing the last browser keeps pending transfers visible, that the Quit choices work and that a saved result remains after its success row disappears.
- 2026-12-30T15:47Z blocked: Waiting for the native window trial in T797. Keep the installed session-end check separate and verify that an interrupted transfer is never repeated automatically.
- 2026-12-30T16:05Z In gh-52787034386 the collapsed group came back when the last browser closed. Ctrl+W and Ctrl+Q kept both pending rows. After SIGTERM the destination and source remained intact, the saved move said Stopped, and Files did not retry it. Explicit Quit and installed sign-out are still separate.
- 2026-12-30T16:06Z The x86_64 comparison is in gh-52787810558. Check the last browser, both close shortcuts, the stopped row and the bytes after relaunch.
- 2026-12-30T16:09Z The x86_64 run matched arm64. Closing the last browser restored the group, both shortcuts kept unresolved rows visible, and relaunch showed the stopped move with the original intact. The saved copy and move results remained after their successful rows disappeared. Explicit Quit and installed sign-out remain open.
- 2026-12-30T16:12Z blocked: Both Linux trials kept the group open after the last browser closed. Waiting for the T797 conflict correction and an installed session. Verify explicit Quit and sign-out independently from Ctrl+Q.
- 2026-12-30T22:29Z At eff6f969eb both live trials retained unresolved work after closing the browser and using Ctrl+W or Ctrl+Q. Reopening after termination did not replay a pending move. The keyboard shortcut currently means Close. The test does not claim explicit Quit or session sign-out.
- 2026-12-30T22:29Z blocked: Waiting for an installed session with the Files transfer window. Exercise explicit Quit and sign-out while a transfer commits and a move awaits a decision.
- 2027-01-01T15:02Z Image 40 (desktop 90): this cannot be seen on an installed system yet. Installed Files has no way to start a copy or a move: no menu item, shortcut or drag, and useTransferSelection has no caller, on main too. The open line needs that piece first.
