---
id: T117
title: Files app: nothing is hidden, and a folder opens instantly (D90, D91)
status: done
owner: apps coordinator
area: apps
created: 2026-12-18
updated: 2026-12-23T11:46Z
---

## Goal

Requirements for the future Files app; no work to start now.

The owner, 2026-12-17: "No concept of hidden files. The user should feel in control and always see what's there. For flatpak apps, I think we'll put their home inside the folder mounted in their own app data or something."

And: "As much as possible we should aim for instant load time when opening a folder.

That will be done through heuristics to preload the content of folders, and register file watchers to update that cache while we maintain it.

This should also be the case when no Files window are visible, so that opening a window is always INSTANT."

When the app is built: a design for each (Q205, Q206), with the OS coordinator where it touches the app model (where a containerized app's home goes) and the guarantees (something keeps the cache current with no window open: D85, D86).

## Done when

- [x] A design for showing everything (Q205) and for the folder cache (Q206) put to the owner.
- [x] The Files app shows every entry of a folder, with no setting or key to hide any.
- [x] Opening a folder the cache holds draws its content in the first frame, with no window open beforehand; measured and held by a check.
- [x] Checked by the coordinator and on main.

## Log

- 2026-12-18T01:11Z The owner, 2026-12-17: "The 'nothing runs unseen' rule doesn't apply to our own system apps, especially the Files app, as its such a core part of the DE."
  - So the folder cache may be kept with no window open and no indicator; D85 carries the refinement, and the OS coordinator is told.
- 2026-12-18T22:46Z Held, not worked on: the owner, 2026-12-18, "Actual apps will also be a different coordinator."
  - This task waits for the apps coordinator; the kit coordinator only keeps the watch on the area until then.
- 2026-12-22T03:16Z assigned: apps coordinator
- 2026-12-22T13:19Z started
- 2026-12-22T13:19Z The owner, 2026-12-22, answering T118
  - “Yes for files. Remember the design goal: speed, speed, speed. We should have heuristics and other techniques to preload subfolders or other likely folders (maybe based on first click of double click, or cursor position) so that it feels instant in most cases. Same for new window open. We can even watch for directory changes so that our temporary cache is up to date.”
- 2026-12-22T13:22Z T485 found that Kit exits when the last window closes. Measuring a second open in a warm process would miss this cost. Separate the time to get the first directory listing from time to the first frame that contains the right rows.
- 2026-12-22T13:32Z Proposal for the first window in spec 16 (eff878b8). Show every entry in Home, including dotfiles. Keep Home and recent listings warm, with first-click preloading for ordinary folders.
  - Start at three reads, 16 watches and 20,000 idle entries. Measure to the first frame with the right rows after a change while all windows are closed. Kit T486 covers keeping the process alive.
  - The Linux checks caught a stale child after a parent move. T483 fixed it. T484 now holds oversized Home through the first subscription.
- 2026-12-22T13:34Z OS reports that new accounts start with an empty Home today. T493 is settling standard folder names and creation. Files can show an empty folder and list actual directory names without requiring that choice.
- 2026-12-22T13:35Z checked: A design for showing everything (Q205) and for the folder cache (Q206) put to the owner.
- 2026-12-22T13:35Z T495 starts the SQLite state model with two windows and separate identities. This part can move independently of the T484 visual review and compositor placement.
- 2026-12-22T13:37Z Kit measured a demo reopen at 1.3 to 5.9 ms, compared with cold medians of 53 and 70 ms (T486). The demo kept 87 to 91 MB of private dirty memory after closing. Measure actual Files and the first correct listing separately.
- 2026-12-22T13:41Z T486’s second demo run separated the first frame at 32 ms from content at 63 ms. A retained process with two allocator arenas used 35.5 MB of private dirty memory and reopened in 1.7 to 3.6 ms. These figures are for the demo only.
- 2026-12-22T13:43Z Kit T509 reproduced the rollback bug. Files starts its reader outside the transaction. The controller in 2c9dc334 uses live snapshots without repeating SQL for renders. The off-screen design fixture is unchanged.
- 2026-12-22T14:46Z The T484 design thread has a new iteration with filled icons. The Files defaults omit Pictures and Music. Existing entries stay visible. OS incorporated the feedback in T493.
  - Kit took T521 for the column option and is building the kept process under T486. Files waits to declare that field until it lands.
- 2026-12-22T14:53Z T484 iteration 3 covers text, spacing and folder icon color. T523 carries the shared changes to Kit. Added image thumbnails to the roadmap as T524.
- 2026-12-22T15:12Z The first design review passed in T484. The real window is entering verification, with the shared table changes in T521 and T523.
  - An independent review in T495 covers recovery and the transition to a process that can keep Home warm with no window. Kit T486 has measured a demo. The actual first correct Files frame remains to be measured.
- 2026-12-22T15:19Z T483 reproduced and fixed a missing ancestor watch and a warm reader seeing a known stale listing. The new tests passed on Linux arm64 and macOS. An unreported ancestor move can take two seconds to be detected.
  - Files now uses the shared Table on its branch. Kit has the color choice in T523. T526 is checking whether Linux filenames that decode alike stay separate.
- 2026-12-22T15:23Z Read the remote Linux log for aaf8d7fc. All 13 real-window checks passed. In one warm Documents trace, the first changed draw came 4.69 ms after the second press. That frame and the next contained exactly .private and Guide.md in order.
  - This measures one draw in a running window. It excludes compositor presentation, a new window after closing all windows and the more recent cache changes.
- 2026-12-22T15:26Z Reviewed the full Linux arm64 log for a4099354. 24 unit and 26 window checks passed, including all four formerly ambiguous names with independent selection. The warm Documents trace took 3.58 ms from the second press to a complete changed draw.
  - Measuring repeated cold, first-click and warm folder opens while T484 waits for the shared Table. Keeping activation of a new window separate.
- 2026-12-22T15:26Z Starting repeated folder-open measurements at a4099354 with a generated Home, warm folders, first-click predictions and an uncached path. Keeping startup separate and checking every drawn transition for the correct rows.
- 2026-12-22T15:27Z Plan for 30 fresh processes on headless Linux. Use two 1,000-entry folders, alternating which opens via a sidebar click without a hint and which opens via a first-click prediction. Repeat each action warm in the same process. Time the native enumeration separately from input to draw.
- 2026-12-22T15:28Z Started bounded Linux run 20261222-152811-dff2 on the existing signed Files tip. The experiment stays in ignored build/. No branch or workflow change.
  - Generated Home has 64 entries. Each 1,000-file target has unique ordered names. The measurement uses actual button and draw timestamps, compares drawn row IDs, labels and positions with the settled frame, and times readdir separately.
- 2026-12-22T15:29Z The optional Node read probe saw no events in the real window. Repeated the cache-only benchmark separately under the shared lock on local Linux arm64 with a generated memory-backed filesystem.
  - 100 samples, p50/p95. Cold Home (1,001 entries) took 212/980 µs, hint to 1,000 child entries ready 224/747 µs, lookup after hint 0.17/0.54 µs, Home lookup and subscribe 0.87/5.21 µs. These samples are separate from remote window times.
- 2026-12-22T15:30Z Linux arm64 run 20261222-152811-dff2 passed, 30 fresh processes, 120 opens in all. Each target held 1,000 ordered files in memory-backed Linux storage. Cold means a new app listing, with filesystem buffers warm.
  - Time from the opening button press to the first correct draw, p50/p95 in ms. Cold sidebar 17.61/22.99, warm sidebar 13.47/16.00. First-click prediction 19.47/25.40, warm double-click 20.64/23.70. For doubles the clock starts on the second press. Predicted presses were 113.52/120.38 ms apart.
  - First changed draw had all 20 visible rows in order on 30/30 predicted and 60/60 warm opens. All 30 cold opens drew zero target rows before the correct frame. No regression to the wrong rows after the first correct draw. Compare the same gesture when judging latency.
  - Startup to Kit first-frame event was 69.21/75.31 ms. Home rows were checked afterward. An explicit later presentation was display-confirmed, which does not timestamp the first correct frame. Physical display time is unmeasured.
- 2026-12-22T15:30Z The repeated cold sidebar gap makes favorite folders candidates for targeted hints. The hint on the first click of a double click produced correct rows at the first change on every attempt. No evidence here for a pointer-movement hint.
  - T486 must still retain the Files process and cache after the last window closes. Measure idle use and reopen after changing the folder with zero windows, including first correct presentation. Current startup opens a fresh database row in each new process.
- 2026-12-22T15:30Z Checked the 120 folder-open traces. All 90 warm or predicted opens showed the expected rows on the first changed draw. The 30 cold sidebar opens all had an intermediate draw without target rows.
  - Assigned a separate comparison for reading ahead on visible Favorites. Preserve startup and the cache limits, check a changed directory and include a genuinely uncached control.
- 2026-12-22T15:30Z Testing a bounded hint for the sidebar favorites in a separate branch. The experiment covers the cold sidebar gap, a genuinely uncached control, changes after preload, and the cost of startup and idle watches. The approved Files branch stays unchanged.
- 2026-12-22T15:31Z The separate sidebar-hints branch queues only first-commit favorite directories. The current list caps this at three. Missing folders, links and later Home churn trigger no speculation. No extra scan of descendants. Workspace type check and 24 applicable macOS checks passed.
- 2026-12-22T15:32Z Signed 3b239ca3 on kit/files-sidebar-hints, [skip ci]. Bounded Linux run 20261222-153219-b62f repeats the window checks and 30 launches.
  - The experiment changes one preloaded folder before its first open, double-clicks a non-favorite, and adds Desktop after the first Home commit as the uncached control. It checks the app’s Linux watches.
- 2026-12-22T15:33Z Measured the additional cache work separately on local Linux arm64, 30 generated samples per case in memory-backed storage.
  - Two 1,000-entry favorites took 0.62/0.97 ms wall, 1.42/2.62 ms CPU and about 268 KiB median extra JS heap. Three took 0.80/0.97 ms wall, 1.72/2.39 ms CPU and about 402 KiB. The calls returned in 22 µs at median.
  - Three 21,000-entry favorites exceeded the cache budget and were immediately evicted. That still cost 8.55/28.93 ms wall and 15.46/65.33 ms CPU. Kit Sidebar exposes selection only, with no separate press-down hint.
- 2026-12-22T15:34Z The three-reader limit prioritizes visible requests in the queue. A read already running keeps its slot, so three simultaneous hints can delay real navigation.
  - Local Linux alternated 0, 1, 2 and 3 concurrent favorite hints immediately before subscribing to an unrelated 1,000-file folder. Thirty trials, p50/p95 in ms. With 1,000-entry favorites, unrelated listing was ready in 0.44/0.56, 0.50/0.61, 0.61/0.93, 0.61/0.88.
  - With 21,000-entry favorites, 20 trials gave 0.54/1.01, 0.93/3.38, 1.80/5.72, 1.59/5.55. One hint at a time protects two slots, trading three more milliseconds for completing all oversized scans.
- 2026-12-22T15:35Z The concurrent trial 3b239ca3 passed Linux arm64 run 20261222-153219-b62f. 25 unit and 26 real-window checks passed, followed by 30 processes and 180 opens.
  - First correct draw p50/p95 ms. Hinted sidebar 14.63/18.37 and warm sidebar 14.38/18.11. A watched rename 125 ms before first open gave 15.90/19.60. All had 20 correct rows on the first changed draw in every trial.
  - The new unhinted Desktop control took 14.01/16.89 and always drew an intermediate empty list. Prediction for a non-favorite 17.85/25.36 and warm double-click 20.40/23.32 showed correct rows on the first change in all trials. The measured benefit is avoiding a blank draw, without a demonstrated time win over this control.
  - Startup 70.54/74.02 versus 69.21/75.31 ms previously. The two speculative watches showed up alongside Home in 28 initial readings. Two readings saw no watches. The control was never observed under watch before opening.
- 2026-12-22T15:35Z Signed local 021d986d serializes the hint loop and stops after Home closes or changes. It leaves two reader slots for navigation and refresh without lowering any cache limits. Workspace type check and 25 applicable macOS unit checks passed, including the shutdown case. The repeated Linux window measurement applies to concurrent 3b239ca3. No workflow started.
- 2026-12-22T15:36Z Started a final like-for-like Linux check 20261222-153603-6b14 on serialized 021d986d, with the same 30-process benchmark. Serial execution leaves reader capacity but still scans oversized folders before the cache evicts them. No workflow.
- 2026-12-22T15:37Z Checked all 13 Files modules against the component and controller rules. Lock check covers all 19 packages. Final serialized comparison queued for a Linux slot.
- 2026-12-22T15:38Z The final comparison has waited nearly three minutes behind other Kit measurements. Keeping the targeted run queued under the coordinator’s no-workflow direction.
- 2026-12-22T15:44Z The serialized run got a slot at 15:44:15 UTC after 8 minutes 11 seconds in the queue. All 26 Linux unit checks passed.
- 2026-12-22T15:46Z Serial 021d986d passed Linux arm64 20261222-153603-6b14. All 26 unit and 26 mounted checks passed. 30 fresh processes and 180 opens. Fast-forwarded kit/files-window to this version locally.
  - First correct draw p50/p95 ms. Hinted sidebar 14.07/15.88, changed before opening 16.04/18.56, warm sidebar 13.91/15.88. All showed the complete 20 visible rows on the first change every time. Unhinted Desktop 14.04/16.45 always showed an empty intermediate list.
  - Predicted double-click 17.74/23.28 and warm double-click 19.39/21.75 both gave complete first changes. Startup 70.75/74.99, with Home and two favorite watches observed on all 30 starts. Hints remove the intermediate draw at little measured change to startup or latency.
  - The cache can still read and then discard an oversized favorite. Hints stop after the first visible set and run one at a time. Reopen after closing all windows and measuring first display presentation still depend on Kit.
- 2026-12-22T16:59Z Kit landed the shared Table in 8197b0d9. Reviewed the Files diff against its main parent. Only the Files app, its lock entries and one behavior test registration differ.
  - Authorized one combined workflow with the Settings test fixtures. The Files preview remains on its own branch.
- 2026-12-22T17:45Z The separate T552 test reopened Files 30 times in one process. All 31 first draws including the initial one showed the right 20 rows. The test waited for the directory event before asking to reopen. Median time from that request was 16.37 ms and p95 was 27.16 ms.
  - Private dirty memory rose from 50,800 KiB after one close to 163,296 KiB after 30. Two watches throughout. T552 is isolating the cause with Kit aware via T541. A normal second launch is still to test.
- 2026-12-22T17:59Z The read-only Files window landed on main at 02a85204 after the retry of the unrelated notification animation check passed in 10m43s. The merged lock check covers 20 packages. Clean Linux launch verification is in progress. Windowless reopen is on a separate branch under T552.
- 2026-12-22T18:05Z checked: The Files app shows every entry of a folder, with no setting or key to hide any.
- 2026-12-22T18:05Z checked: Checked by the coordinator and on main.
- 2026-12-22T18:05Z Verified the landed Linux app in both appearances. Reopening with every window closed remains open. A separate in-process check in T552 now shows 30 of 30 correct first draws even immediately after a rename. Production second launch awaits Kit T486 step 2.
- 2026-12-22T18:05Z Notified Kit and OS for T299 and T519. Files is in the root workspace lock on main. The image must include its app inputs on the next relevant pin. Full windowless activation still needs T486 step 2 and T552.
- 2026-12-22T18:21Z Kit step 2 now delivers a second launch to the running app. Resuming T552 on the production interface. The current image has not been updated.
- 2026-12-22T18:34Z Read all jobs of main run 51129742704 on 02a85204. All 18 that ran passed on the first attempt, including both Linux architectures, macOS and the debug check. T552 still covers reopening from the desktop.
- 2026-12-22T18:45Z Checked Kit T185 at 3365bb2c against Files and T552. Files uses the shared frame, sidebar, toolbar and icon buttons with no custom chrome color. Recheck both appearances when verifying the next landing from main.
- 2026-12-22T19:05Z The windowless activation change landed in 4aa9d227c. Verifying the first draw and retained window state on this commit.
- 2026-12-22T19:06Z The installed app on main 4aa9d227c passed all 71 checks. All 61 first draws of a 1,000-entry folder and all 30 second launches displayed the current rows immediately. Inspected Home in light and dark, including .profile.
  - Kit T541 follows the memory growth across repeated closes. T562 checks generated launch settings and T557 handles folder arguments. No OS image claim.
- 2026-12-22T19:06Z checked: Opening a folder the cache holds draws its content in the first frame, with no window open beforehand; measured and held by a check.
- 2026-12-22T19:07Z done
- 2026-12-23T11:34Z Kit T674 landed earlier on main but the design rounds ran older canvas code. I checked all eight registered Apps preview branches and both superseded branches. The complete canvas source now matches f22512843 on ten signed commits, with the existing samples preserved.
  - All typechecks passed using the design dependencies, including the proposed apps package for T644. The only existing remote, kit/files-window, is updated at 47ddf11b9. Four saved open statuses pointed to exited processes. No live gestures or owner window input.
- 2026-12-23T11:46Z Files declares its Home scope on main at f7d33e58d, following Kit 91c3f27d8. Requests outside Home return an error before opening a window. Both Linux runs passed. OS has the revision for the next desktop pin and the image test in T631.

## Result

The read-only Files window is on main at 02a85204, with reopening from a retained process in 4aa9d227c. Home lists every entry, including dot names, and follows disk changes while all windows are closed.
Checked both appearances and first draws after a rename. The tests measure through the first Kit draw. Desktop folder arguments, thumbnails and the image launch settings remain separate work.
