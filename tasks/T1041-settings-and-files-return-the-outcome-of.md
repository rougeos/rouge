---
id: T1041
title: Settings and Files — Return the outcome of showing one measured entry
status: done
owner: kit-coordinator
area: kit
created: 2026-12-23
updated: 2026-12-26T15:32Z
parent: T802
---

## Goal

Storage wants to show a large personal file in Files. A folder launch alone cannot say whether the file was selected. A generated example in Apps T1040 opened a different folder when using the displayed name.

Check the smallest request that can reach Files with the exact entry under Home and return its outcome to Settings. Keep the design open while T802 is under review. Coordinate how to refer to a measurement with OS T803 and Apps before building a new interface.

## Done when

- [x] Review the existing launch path with Apps. Distinguish delivery, a confirmed selection, a refused request and an unconfirmed or missing item. Preserve ordinary Open and the D504 refusal before disturbing Files.
- [x] Propose a test for starting Files and for an existing browser. Cover two identical display labels, replacement after measurement and a refusal. Keep current access limits and keep paths out of error messages.

## Log

- 2026-12-23T21:06Z started
- 2026-12-23T21:06Z Started a one-page proposal, no code, on kit/t1041-show-item from the joint tree.
  - A request of its own, answered by Files; ordinary Open unchanged. Only apps outside a sandbox may ask, as with openFile (the kit coordinator).
  - Asking OS (T803) and Apps (T1040, T1042) first how the measured folder and item are proved.
- 2026-12-23T21:06Z Suggested Settings behavior for review. If Files shows and selects the file, let the revealed row speak for itself. Show no extra message.
  - Refused — “Files can’t show this item here.”
  - Missing or replaced — “This file is no longer at that location. Refresh Storage to see the latest files.”
  - Unconfirmed — “Files didn’t confirm whether it showed this item.” Do not repeat the request automatically.
  - A same-name replacement and a changed parent both count as missing the measured item. A fresh size alone says nothing about replacement. Use the result of a presented selection if Kit can report it.
- 2026-12-23T21:07Z The proposal is on kit/t1041-show-item at 9682f01ad: kit/docs/proposals/show-in-files.md. Nothing is built or run.
  - A request of its own that Files answers: shown, refused, changed, or unconfirmed. The window comes forward only once Files has matched the folder and the item.
  - Files says shown after a frame with the row selected and in view was presented, as Apps asked. Settings' wording is Apps' own.
  - Open: what a storage reading can give (T803). A reading from a snapshot gives other identities, so every item would answer changed.
- 2026-12-23T21:08Z Took in the result of T1042 at 9c9a904b8: Files saves the matched identity with the selection in one write, and looks only once.
  - Before it says shown, it checks that the visit and the listing are still current. One more test case for a replacement between the match and the frame.
- 2026-12-23T21:08Z Three points from Apps' reading are in, at dadde3317: zero bytes for an item directly in Home, one valid name, and a visit overtaken before its frame answers noAnswer and never comes forward.
  - The page says that the late second look of T1042 was held back on purpose.
- 2026-12-23T21:08Z checked: Review the existing launch path with Apps. Distinguish delivery, a confirmed selection, a refused request and an unconfirmed or missing item. Preserve ordinary Open and the D504 refusal before disturbing Files.
- 2026-12-23T21:08Z checked: Propose a test for starting Files and for an existing browser. Cover two identical display labels, replacement after measurement and a refusal. Keep current access limits and keep paths out of error messages.
- 2026-12-23T21:08Z Apps read the page and agrees: the four outcomes, the match saved in one write, and the condition for shown. Both items are ticked.
  - Waits for the kit coordinator's reading and for OS's answers on T803.
- 2026-12-23T21:09Z T1042's comparison is done: only a pause before the second look began let a replacement through. Pauses inside the real identify step did not, so no race was seen in an ordinary run.
  - The page says this already, at dadde3317, and does not change. The single write also covers a quit between two writes.
- 2026-12-23T21:16Z Accepted by the kit coordinator, with one change, in at 584212927: a refusal carries its reason (notInHome, notAllowed, busy, notSupported). Settings disables the button while a request is under way.
- 2026-12-23T21:16Z blocked: Building waits for OS's answer on T803: whether a storage reading can give the exact names and both identities of the live folder. The page is accepted, at 584212927.
- 2026-12-23T22:44Z The proposal is on main in 7851b3417.
- 2026-12-24T10:42Z Apps T1398 checked the condition in the proposal. The T803 design leaves Large Files to an ordinary program in the account. On a live generated Linux folder Kit identifyEntries supplied the exact parent and item identities on both sides of a size reading. We can keep the exact bytes and both identities for a measured row.
  - A same-size replacement passed a check that first collected identity after measuring. Checking on both sides refused that replacement. The Files trial also refused a hard link in a replaced parent. Leave the action unavailable if either identity is missing. This was a controlled trial, without portal delivery or a real window.
- 2026-12-24T18:07Z The condition for building is met: the list of large files is made by an ordinary program in the account, which can keep the exact names and both identities (Apps, T1398). Nothing is needed from the OS side for it. The two points of that trial go into the page when it is built: both identities are taken before and after the size is read, and with either one missing the action is not offered.
- 2026-12-24T18:07Z unblocked
- 2026-12-24T18:51Z assigned: t1041-show-in-files
- 2026-12-24T18:53Z started
- 2026-12-24T18:53Z Read the page and the dialog path on kit/t1041-show-in-files.
  - The brief's kit/system is not a bus service (a child on a pipe); the method goes beside the file dialogs, in the native module's bus.
  - Sent the plan to the kit coordinator; waiting for its answer before building.
- 2026-12-24T19:00Z Built (527908592 on kit/t1041-show-in-files): core rules and one-request book, ShowItem1 on Files' bus name, showInFiles and serveShowRequests, a stand-in for Files and its behaviour part. Hosted job gh-51648815023 is running its first check.
- 2026-12-24T19:28Z A refused caller (sandboxed or too fast) is now answered with a bus error and its call left unread; the one failing check of the last run. Check job gh-51652914955 and fault job gh-51652929023 started on 43ff4487f.
- 2026-12-24T19:40Z Check job gh-51652914955 is green: kit-core 395 passed, clippy and typecheck passed, apps tests 79 pass 0 fail 1 skipped, every show-in-files check passed. Fault batches A and B were each caught; batch C did not build (my fault script) and is run again as gh-51654698240. Merged main; the whole workflow kit started on 80670bf39.
- 2026-12-24T20:04Z Outside read's findings 1-9 repaired and main merged, head 00ee885d1. Check job gh-51658086260, the four faults of 1-4 in gh-51658099952.
- 2026-12-24T20:19Z Kit coordinator: the repairs after the outside reading are read and accepted (0da5ee917). Of twelve findings nine points were made, four of them before it could land.
  - The one that mattered beyond this task: opening a file took the person's press before the bus was reached, so a request that got nowhere had used it up. It is as before again, with a case that fails with the other order.
  - Left: the job with the faults put back, the full run on the merged head, and the second reader's half (after 26 December).
- 2026-12-24T20:25Z Repairs green in hosted jobs: backend tests 73 pass, clippy passes, and each of the four faults of the outside read's findings 1-4 was caught (gh-51658861673, gh-51660661807). Whole workflow kit started on c0dad9d70.
- 2026-12-24T20:45Z Built and checked, not landed: head c0dad9d70 on kit/t1041-show-in-files. Workflow kit run 51661230356: every job that counts passed, show-in-files 18 of 18. Report sent to kit-coordinator.
- 2026-12-24T20:45Z Kit coordinator: accepted. The full run 51661230356 is read on every arm64 job and macOS: no failure, every check of the thirteenth build is there, and 18 new ones (show-in-files.*) pass.
  - Not seen yet: a real raise and focus under our compositor, on an image. The x86_64 jobs are read as they end.
- 2026-12-24T20:45Z blocked: built and accepted; it lands after the second outside reading, which waits for T1487 (or 26 December)
- 2026-12-24T21:10Z Kit coordinator: the rest of run 51661230356 is read too: x86_64 and macOS 27 pass, with nothing missing. Only the second outside reading is left before it lands.
- 2026-12-24T21:56Z assigned: kit-coordinator
- 2026-12-26T06:04Z Merged with today's main (d07260cc4); plain tests pass. The framework's whole check runs on this tree, on arm64. Next: the second outside reading.
- 2026-12-26T06:32Z The framework's whole check on the merged branch (d07260cc4, arm64, run 51906760403), read by the coordinator: all of this task's own checks pass (`show-in-files.*`, 18 names), and every name main has on these machines is there. Two lines are red, both of one menu in `popup_blur`: an Escape sent right after the menu's first picture never closed it.
  - This branch changes nothing about menus. The fault is filed as T1584. The branch gets a whole green run before it lands; it waits for the second outside reading.
- 2026-12-26T12:33Z Points of an outside reading, taken: each group checked in the source, a list of repairs sent to kit-coordinator before any code.
- 2026-12-26T12:36Z The points of a second outside reading are taken: the agent's list of repairs is approved, and one check goes with each. After them it goes into one tree with the password at the lock (T1516) and the windows' return (T426), with whole runs of its own.
- 2026-12-26T12:41Z Points of an outside reading, taken, with a check for each group; commit 7979dc523 on kit/t1041-show-in-files. Not compiled or run yet: kit-coordinator reads it first.
- 2026-12-26T12:43Z Read and accepted by kit-coordinator; main 017dc27c9 merged (head dea53ce4e). Hosted job started: build, unit tests, clippy, types and the two behaviour parts.
- 2026-12-26T12:56Z Head dea53ce4e green on a hosted arm64 runner: core 404+ and backend 73 tests, clippy, types, apps tests 79 pass 1 skipped, show-in-files and launches 217 PASS, 4 UNJUDGED (launches checks that need a namespace the runner does not give). Fault runs started.
- 2026-12-26T13:13Z Head 69b64e888: show-in-files 24 of 24 PASS on the build machine; every fault of the outside reading's points was seen caught by its check (one check was repaired first, then seen to fail).
- 2026-12-26T15:26Z done
- 2026-12-26T15:32Z Correction to the result above: what is on main is the framework's side, the request, its answers and a window that serves it, seen in Kit's own example app.
  - The Files app does not serve such a request yet, and an app that asks hears that nobody answered. That is T1710.

## Result

On main in 4d1679ffb: Files opens the folder of an item that another of our apps points at, and selects it; the whole runs 51964774395 (kit) and 51965202683 (desktop) read job by job.
- Each answer is its own: shown, not there any more, refused, or not confirmed. No path is in an error's text.
- Still to be seen on an image: Files coming to the front by it.
