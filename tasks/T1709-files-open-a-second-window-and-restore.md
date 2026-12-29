---
id: T1709
title: Files — Open a second window and restore both in the same process
status: done
owner: apps-coordinator
area: apps
created: 2026-12-26
updated: 2026-12-29T10:46Z
parent: T1490
preview: canvas kit/t1709-new-window: Apps/Files/New Window
---

## Goal

T1706 found that the running Files launcher can show one browser. The window database can already give two browsers independent rows. Kit T820 provides multiple windows in one process. Connect them to an explicit New Window command.

Keep ordinary activation and folder Open distinct from New Window. T1684 covers the first known window in the desktop’s restore offer. Extend that path after Kit’s T1509 integration. Keep the one folder cache, transfer queue and database alive until the session ends.

## Thread

- 2026-12-26T16:37Z agent, iteration 1: Start in Downloads with City guide.pdf selected. Choose File → New Window beside Search to try a fresh Home. File → Close Window returns to Downloads with the selection intact.
  - The preview shows one window at a time. It models two visits, so you can only open a second window and close that one.
  - Does starting in Home feel right, or would you prefer the new window to start in the current folder?
- 2026-12-27T13:07Z owner: Let's start new window in current folder.
- 2026-12-27T13:07Z agent, state: I’ll have New Window start in the current folder. Each window can then navigate independently.
- 2026-12-27T13:12Z agent, iteration 2: New Window now starts in the folder you are looking at. The second visit starts with nothing selected.
  - Try Downloads, then File → New Window. Visit Documents and choose File → Close Window to return to the original selection. Try again starting in a different folder. The canvas still shows one window at a time.
  - your turn: Does this match what you wanted for New Window?
- 2026-12-28T10:02Z owner: Yes that's good. But just to be clear: that file menu won't be there.
- 2026-12-28T11:27Z agent, state: Yes, the File menu beside Search was just for the preview. New Window will use the desktop’s File menu and shortcut. It will open the current folder with nothing selected, leaving the first window intact.
- 2026-12-28T11:54Z agent, state: New Window is on main. Use Command+N or Ctrl+N, depending on your shortcut setting. It opens the folder you’re looking at with nothing selected. The first window keeps its selection, search and history. There is no File button beside Search.
  - Both Linux test desktops restored the two windows after a restart. The installed desktop check and the desktop menu are still to come.

## Done when

- [x] Review the New Window command with the owner. Check that a new browser has a new identity, follows the last used view per T786 once available and can navigate without changing its neighbor. Keep commands with the focused window.
- [x] Check both close orders, closing during a read, activation and an outside Open. Only the first new window reuses the last place. Confirm that a closed controller cannot touch a replacement, and closing one browser leaves transfers and the other browser alive.
- [x] On restart, restore each known offered window once with its own folder, selection, size and position. Keep an unknown, missing or repeated ID from displacing another. Verify through the installed launcher on the desktop.

## Log

- 2026-12-26T15:28Z Confirmed the active session has one browser and no New Window command. T820 supports several windows per app. Keep T1684 with Kit’s T1509 integration and review the additional browser against that handoff.
- 2026-12-26T15:35Z Kit T1713 tracks how to tell which window presented a change. The ordinary commit notification can be supplied by the other browser. Keep this distinct from opening a second browser.
- 2026-12-26T15:36Z started: Tracing the supported Kit windows and restore route for New Window, focused commands, close and activation. This pass covers feasibility only.
- 2026-12-26T15:38Z Kit accepted T1713 for build 30. The proposed presentedIn waits for the named window alone. Asked that a replacement with the same placement ID cannot finish the original wait and that an expired request can release its wait while the window stays covered.
  - Files must still check the private row key, visit, listing and selection after the frame. The single browser in T1710 can proceed with the existing notification.
- 2026-12-26T15:38Z Kit agreed to both requirements. The proposed presentedIn(windowId, { signal }) will release the wait on abort or close and return isShown false. Reusing a placement ID cannot confirm an earlier frame.
- 2026-12-26T15:38Z Kit T820 gives each real Window its own keyboard and command surface. Files already owns one registry per browser. Keep the New Window handler in that browser’s command scope.
  - The launcher at ad101cd74 still has one active browser, one pinned visit and a single lifetime. Its restore selects one row and skips later offers once a browser is open. T1509 calls for all matching windows in one commit.
- 2026-12-26T15:42Z Generated SQLite rows on ad101cd74 plus the d80d6c263 window changes kept the two lifetimes separate in both close orders. A replacement had the last placement, a different key and an empty fresh visit. A stale write failed, and the two retained sizes reopened under the right keys.
  - The Kit 7051073c9 test host exposed a separate Open reply race. After an accepted Open for placement P on root 1, close and Activate can put P on root 3 before Kit resolves the answer. The outgoing launched reply then names 3. This concerns bringing a window forward. T1713 covers a different question about drawing.
- 2026-12-26T15:45Z With no replacement the delayed Open answer names the vanished placement P. Kit can keep that name for a future window within its ordinary 500 ms launch wait. Asked the coordinator to separate this case from an intended new window still waiting to mount.
  - T786 and T875 cover view and preferred width. Schema v6 already stores width per row. New rows still start at 200 pt and List is the only live view. A last-used choice must survive removal of its row. T637 remains separate.
- 2026-12-26T15:47Z Replayed both close orders and both Kit cases. The delayed reply named root 3 or the vanished placement P. Recorded T1715 with Kit for the reply and focus behavior. The replay observes the wire, not desktop focus.
- 2026-12-26T15:47Z Feasibility review complete. The four isolated diagnostics repeated, including the delayed Open misdirection. No native display or installed app was run.
  - Recommended a session with per-browser command scope, cancelable visits and private keys. Mount the known offered rows in one commit with each placement and saved size. Refresh folders independently. Keep the shared transfer queue alive when a browser closes.
  - Still needed are command design, integration after T1509 and T1710, the Kit reply review and installed two-window checks. All three completion items remain open.
- 2026-12-26T15:48Z blocked: Resume the launcher work on the combined T1509 and T1710 code. Kit T1713 and T1715 cover presentation and the lifetime of the Open target. Review New Window before verification.
- 2026-12-26T15:54Z Kit accepted T1715. Files must keep the private browser it chose at Open and answer false if that browser is gone. Kit binds the ID when the handler answers. Losing that window later must not raise a replacement. A cold request for a window yet to mount can still name it.
- 2026-12-26T16:08Z The T1715 replay now refuses both late answers on 70991828d. T1720 can prepare the per-window view and sidebar width while the launcher waits for the combined Files changes.
- 2026-12-26T16:24Z unblocked: Resuming the independent design round only. The launcher, external Open and restore checks remain separate.
- 2026-12-26T16:24Z started: Checking whether the focused canvas can show File > New Window with real sibling windows and separate command targets before building the sample.
- 2026-12-26T16:25Z Kit’s focused canvas mounts the selected entry below its stage and frame. A real Window under another element is refused, so an entry cannot display two native sibling windows. Reported this to the coordinator before any preview work. Checking the supported command and sample controls.
- 2026-12-26T16:30Z Preparing one canvas surface with the existing Files frame, commands and generated folders. File > New Window or Mod+N proposes a fresh Home. Closing that example returns to the previous browser.
  - The first visit stays mounted with its commands suspended. Native focus, restore and the actual session remain for the later integration.
- 2026-12-26T16:33Z The Files types pass on 51b1cafe4. The first drawings put File by itself under the title and its menu covers Home in the sidebar. Moving the same menu beside Search in the existing toolbar for comparison.
  - No available Mac module matches 51b1cafe4. These drawings use matching Kit 99c7bd49e and the preceding Files navigation hook in private copies. That Kit predates presentedIn.
- 2026-12-26T16:34Z The one-browser-at-a-time New Window sample is ready for coordinator review on kit/t1709-new-window. File sits beside Search. The opening Downloads browser has City guide.pdf selected. The proposed second browser starts in Home. Its Close Window command and close light only return to the previous visit.
  - Scoped Files types passed. Inspected light and dark offscreen compositions at 1× and 2× using the older matching module. The separate drawings do not check transitions, focus or native delivery. No registration, launcher change, commit, checks or workflow.
- 2026-12-26T16:37Z preview: canvas kit/t1709-new-window: Apps/Files/New Window
- 2026-12-26T16:37Z Reviewed the local design in d4bba787f with its File menu beside Search. Files types pass. Checked both menu states, Downloads and Home in offscreen drawings on the previous available Kit and navigation hook. The current native module, keyboard delivery and transition have not been checked.
  - The canvas can show only one browser at once. It keeps the first visit mounted and hides it while the Home example is open. This limits the example to two visits.
- 2026-12-26T16:47Z No cached module matches the design branch. Started a low-priority native canvas build for the exact revision to check its drawings offscreen. The one-browser preview and the installed launcher remain separate.
- 2026-12-26T16:53Z Inspected the current d4bba787f offscreen at 1× in light and dark. Downloads shows City guide.pdf selected with New Window enabled. The Home example has Close Window enabled. Each menu fits at the preview size.
  - The first scratch bundle resolved the main checkout’s older React package. Ran again with the worktree’s own dependencies and its freshly built module. These are separate stills with the menu or second visit preset. No native sibling window, shortcut delivery, focus or transition was tested.
- 2026-12-26T17:01Z Kit’s launch fix is on main at be8a62d11. The current Files launcher rejects pending and queued Open requests when its window closes. Keep that test on each individual window in the multiwindow launcher.
- 2026-12-26T18:03Z Kit’s T1509 is on main in 4f3325d13. T1748 checks restoration of two existing placements with independent reads. This leaves the starting folder for New Window and its design with the current review.
- 2026-12-26T18:11Z T1748 passed all ten cases in the coordinator replay on 4f3325d13. Bind each restored browser to its private key and each read to its visit. Keep one shared cache, queue and database.
  - The model handles the two orders independently. An installed check still needs both windows in a single render, correct focus, selected rows and the reply to an outside request.
- 2026-12-26T18:21Z T1750 passed in the private launcher with both close orders. Capture the browser record at dispatch. Check that same record again after every delayed reply. A reused placement and a frame from a sibling cannot identify that record.
  - Target choice and actual focus, native file identity and the visible selected row still require the installed desktop.
- 2026-12-26T18:43Z Desktop 30’s main run also saw a delayed restore in the compositor under x86_64. T426 tracks the window record arriving too late for the first frame. Keep this separate from the private Files launcher result and recheck the first placements with the installed session.
- 2026-12-26T23:08Z Kit T1806 plans to start the previous session’s apps at sign-in. Files already starts without a window. Its handler ignores a restore while a folder is opening or a browser is showing. T1834 checks both request orders on main.
  - I flagged a possible late Activate when Files has already claimed the restore. Kit will check the framework before landing, then try warm Files, a manual Open and Shift on the image in T426.
- 2026-12-26T23:17Z I reproduced the 12 T1834 orders and a failing recovery check. During a lookup of a missing folder, Files answered a later restore without a window and then refused the Open. Before or after that lookup the same saved offer worked. The saved row survived in all three cases.
  - Kit confirmed that a separate desktop question can deliver this order. T1837 checks how to keep the offer in Files. The T1806 change to skip an unrequested activation after a restore remains separate.
- 2026-12-26T23:26Z T1837 checked a restore offered while Files was looking up a requested folder. After refusal the original saved visit opened once. A successful request kept its own folder and place. Closing the temporary window canceled recovery and left the saved row intact. T1841 carries the change for the current single browser.
- 2026-12-27T13:07Z The owner, 27 December 2026
  - “Let's start new window in current folder.”
- 2026-12-27T13:10Z The sample now captures the current path on New Window. The new browser has its own empty selection, search and history. The original visit stays mounted.
  - Checked Files types and the light and dark drawings offscreen. The first Downloads example has City guide.pdf selected. The second has three items with no selection. Home also opens correctly as an empty path. No native second window or real input was tested.
- 2026-12-27T13:12Z D556 records the current folder choice. Refreshed the focused canvas from main after the first posting attempt identified an older minimum window width. Scoped types and the six drawings passed again.
- 2026-12-27T13:12Z blocked: Waiting for the owner to review New Window in the current folder in iteration 2.
- 2026-12-28T03:51Z The desktop 45 Files build has no New Window command. The installed check found that the shortcut did not open another browser, as expected. The current-folder design in iteration 2 is still awaiting review.
- 2026-12-28T11:27Z unblocked: Iteration 2 approved. Connecting the command to the focused Files window and checking both windows through the shared launcher.
- 2026-12-28T11:27Z The owner, 28 December 2026 at 10:02 UTC, on iteration 2
  - “Yes that's good. But just to be clear: that file menu won't be there.”
- 2026-12-28T11:27Z assigned: apps-coordinator
- 2026-12-28T11:30Z The preview menu beside Search stays out of the app. Building the new command on kit/t1709-integration with the existing File menu and shortcut system. Kit T2369 tracks displaying the focused app’s menu on the desktop.
  - T1509, T1713, T1715 and T1841 are on main. Check each browser’s own selection and the reply to a delayed Open or Show. Keep the folder cache, transfer queue and database alive when either window closes.
- 2026-12-28T11:36Z The Kit event test restored a second folder into a live session, selected a file there, sent New Window to that browser and closed the new one. The other two kept their own folder and selection. All 13 table tests passed.
  - Two launcher regressions on obsolete saved keys surfaced during the change. Both pass after the fix. The launcher suite passed 94 tests with ten Linux cases skipped locally. Linux checks and the installed trial are still to come.
- 2026-12-28T11:40Z Pushed 3db51dd30 on kit/t1709-integration for Linux checks on both architectures. The local Files run passed 715 with 100 skipped. The last focused run passed 168 with 19 skipped. The updated checks include simultaneous restore offers and a Show request while another window is being used.
  - The compositor test now moves the first window, opens a second with the shortcut, navigates it up a folder, restarts and checks both selections on screen. It then closes the front window. The installed desktop trial remains separate.
- 2026-12-28T11:40Z The short run 52287293522 started on 3db51dd30. The last launcher cleanup widened a reserved UUID to a string. The focused test run passed, but the typecheck caught it after the push. Corrected the type locally and verified it with the Files typecheck. Waiting for both Linux desktop runs to report before pushing again.
- 2026-12-28T11:43Z Checked the logs of both apps-screens jobs in 52287293522. The headless desktops on arm64 and x86_64 both passed all ten files-restore checks. After restarting, both window positions, the two folder selections and the focused window matched. Closing the front browser left the other selected file visible.
- 2026-12-28T11:43Z checked: Review the New Window command with the owner. Check that a new browser has a new identity, follows the last used view per T786 once available and can navigate without changing its neighbor. Keep commands with the focused window.
- 2026-12-28T11:47Z Both unit logs in 52287293522 show only one failed stage, typecheck, with TS2322 for the reserved window key. Each desktop job passed 95 Files checks. The run finished in 6m35s.
  - Pushed the corrected reservation as fcd9d3078. The Files typecheck and a full local rerun passed, 715 passed and 100 skipped. Waiting for the complete branch result on each architecture.
- 2026-12-28T11:51Z Both desktop jobs in 52288476355 on fcd9d3078 passed all 95 Files checks. I read both results. In each, the first window kept “first” selected in Work. The other opened in Work with no selection, then went up to Home with Work selected.
  - The compositor recorded 980 × 600 windows at (10, 20) and (20, 82). The restart check compared the positions, sizes, stacking order, focus and selected rows on both surfaces. Closing the front window preserved the first selection. The two unit jobs were still running at the four-minute mark.
- 2026-12-28T11:54Z Read the final short run 52288476355 for fcd9d3078. In 6m19s, the plan and all four Apps jobs passed. The Files suite reported 815 passes on each processor. The typecheck passed.
  - Both close orders left transfers and the other visit intact. The launcher also passed closing during a read, reactivation, placement reuse, delayed Open and Show on a change of focus, and rejection of results belonging to a closed browser.
- 2026-12-28T11:54Z checked: Check both close orders, closing during a read, activation and an outside Open. Only the first new window reuses the last place. Confirm that a closed controller cannot touch a replacement, and closing one browser leaves transfers and the other browser alive.
- 2026-12-28T11:54Z Landed on main at b34265fc0. The twelve files are all under apps/files. The merged Files tree matches the tested branch. No File button beside Search. T2369 tracks the desktop menu. The production chooser is unchanged and off.
- 2026-12-28T11:57Z Run 52289559139 started on the exact merge. Asked OS and Kit in #15613 for both close orders and the two-window sign-in check on an installed image.
  - I checked the screenshots and accessibility trees from both branch jobs. The only buttons beside Search are New Folder and Rename. The one skip in each unit suite covers an absent thumbnail helper on a system where it was available. Updated the Files guide for the shortcut and restore order.
- 2026-12-28T11:57Z blocked: Waiting for the first installed image with b34265fc0 to check both windows after sign-in from the desktop launcher. T1490 and T1706 cover both close orders. Kit T2369 covers desktop menu invocation separately.
- 2026-12-28T11:57Z OS confirmed the eighteenth joint image will include this change. The seventeenth stays at 58f22078d. OS will send the image version, observations and pictures from the installed launcher, both close orders and the two-window sign-in.
- 2026-12-28T11:57Z blocked: Waiting for the installed desktop check on joint image 18. OS will send observations and pictures for T1709, T1490 and T1706. T2369 covers the desktop menu separately.
- 2026-12-28T12:23Z Main run 52289559139 completed successfully on b34265fc0. Both unit jobs passed. The separate Apps jobs are branch-only and skipped on main. The installed launcher check on image 18 remains open.
- 2026-12-28T12:53Z Check the Files revision inside the image before the installed trial. At 97f3b83f1 the base/joint-18 branch still pins Files to 58f22078d, which lacks both New Folder and Rename (098fe6376) and New Window (b34265fc0).
  - OS moved desktop 55 to image 17. Verify both changes in the published image before checking Home and restoring the two windows from the launcher. Image 18 is the planned target.
- 2026-12-28T13:33Z The image 18 branch at b30f720cf now pins Files to 4c377e2b6. I checked both New Folder and Rename (098fe6376) and New Window (b34265fc0) are ancestors. The installed image still needs verification.
- 2026-12-28T14:45Z Checked the Files revision in each image recipe. Image 17 at 58f22078d lacks New Window and New Folder and Rename. T2385 now uses 658bf0896 for image 18 and image 19 uses 00733f960. Both include b34265fc0 and 098fe6376.
  - OS confirmed the launcher and restore checks for image 18. Still need the installed version, both close orders, and the folder, selection and measured bounds of both windows after sign-in for T1490 and T1706.
- 2026-12-28T14:52Z Compared main 52289559139 at b34265fc0 with branch 52288476355 at fcd9d3078. Main finished successfully on that commit. Its behaviour-1 jobs ran files-home even though the separate Apps jobs were skipped.
  - On arm64 and x86_64 all four results agree. Files passed 815 unit tests with the same one skip for a missing helper. All 95 desktop checks passed, including 10 restore checks. The type checks passed.
  - The 980 × 600 windows at (10, 20) and (20, 82) kept their order, focus and selections after restart. Work had first selected and Home had Work selected. Closing the front window left the first selection intact.
  - Compared the four Home screenshots per architecture and their accessibility trees. Only the Modified times changed. They show New Folder, extension confirmation, a conflicting name and the renamed item. The two-window evidence is in the compositor checks. The installed launcher and sign-in checks remain open with T1490 and T1706.
- 2026-12-28T14:52Z The one skipped unit case tests the missing thumbnail helper fallback on macOS only. Its platform guard skips Linux explicitly. Both close orders ran and passed on both Linux architectures.
- 2026-12-28T15:27Z OS confirmed that the test PC is on image 17. The next planned installation is image 19, which includes image 18. Check the installed version before trying New Window, both close orders and the sign-in restore with T1490 and T1706.
- 2026-12-28T15:32Z blocked: OS now plans to install image 19, which includes 18. Check New Window from the launcher and restore both windows with T1490 and T1706. T2369 covers the desktop menu separately.
- 2026-12-28T16:57Z The image 19 virtual machine in 52330790450 reopened Files in front of the other app after sign-in. Typing Files in the launcher also brought its window forward.
  - This was one window. Check independent folders, both close orders and two restored windows on Station01. The revised image at ad9aa997d5 keeps the same Files sources.
- 2026-12-28T19:16Z OS merged images 18 through 21 at c679471ad. Files is pinned to Kit 64 at 642944739. Requested one installed trial covering two folders, two saved views, window positions, both close orders and a fresh sign-in. The title change in T2451 comes later.
- 2026-12-28T19:16Z blocked: Waiting for OS to install the combined image through 21 and check two windows from the launcher with T1490 and T1706. T2369 covers the desktop menu.
- 2026-12-28T21:01Z On the installed desktop from main (1.20261228.8253, Kit 64), the launcher opened Files. I compared the Ctrl+N, pre-sign-out, sign-in and relaunch pictures. The second Home window opened 32 points right and down. Documents and Downloads came back once each, in different views, at their original sizes and positions.
  - The folders were empty and two development windows covered part of the desktop. The earlier checks on both processors verified focus and file selection. Asked for any installed evidence of those details and the reverse closing order.
- 2026-12-28T21:01Z blocked: Waiting for the remaining installed selection and focus evidence with T1706. Two-window sign-in restore is confirmed for placement, folders and views.
- 2026-12-28T21:06Z The reverse close order passed on image 8253. The launcher reopened Home at the last position in Columns and Ctrl+N placed a second Home separately.
  - OS confirmed that the sign-in trial did not check selected files. Requested two different selections and overlapping windows before and after the next planned sign-out, alongside T2451.
- 2026-12-28T21:06Z blocked: Waiting for installed sign-in with a file selected in each window. Verify both selections and which Files window returns in front.
- 2026-12-29T02:49Z OS reported three sign-ins on the test PC with image 22 (1.20261229.8505). Home and Documents returned once each with their folders, sizes and positions.
  - I compared the pictures. Before sign-out Home had Trip Plan.md selected and Documents was in front with Letter.txt selected. Afterwards Documents still showed Letter.txt. The two windows started by the test image obscured Home and the overlap.
  - Asked OS to minimize only the test windows before touching Files at the next planned sign-in. Their position above Files does not establish whether the relative order of the two Files windows changed.
- 2026-12-29T02:49Z blocked: At the next installed sign-in, verify the selection in Home and which of the two Files windows is in front before activating either. Documents retained its selection on image 22.
- 2026-12-29T03:12Z Desktop 68 includes T741. Reviewed the Files menu on main at fbf812412d. New Window depends on the window’s edit state, New Folder and Rename on the listing and selection. Losing keyboard focus alone does not disable them. No app binds Command-?.
  - On an installed desktop, invoke New Window from the launcher and the shortcut list. Check which window receives it with two overlapping windows. Check the menu bar separately when T2369 lands.
- 2026-12-29T03:23Z Removed the idle macOS compilation cache for the approved New Window preview under the shared build lock. The preview module and its inputs remain available. No change to Files or the installed sign-in trial.
  - The cache measured 26 GiB including shared blocks. Free space rose by about 85 MiB during removal.
- 2026-12-29T06:05Z The menu bar now follows the front window on main with desktop 69 (T2369). Kit expects image 25 to include it. With two Files windows open, check that New Window acts on the front folder and that Rename follows its selection.
- 2026-12-29T07:24Z On image 23 (1.20261229.8824), OS minimized the test windows after sign-in without activating Files. Documents returned in front in List and Home behind it in Columns with Trip Plan.md still selected. Both kept their size of 680 × 360 and their position.
  - Image 22 showed the selection in Documents. The launcher command with two overlapping windows is a separate check.
- 2026-12-29T07:24Z blocked: Check New Window from the launcher and the shortcut list with overlapping Files windows once desktop 68 is installed (T741). Check the menu bar on desktop 69 (T2369).
- 2026-12-29T07:36Z Correction after inspecting the sign-in picture from image 23. I previously recorded both windows at 680 × 360. Only Documents was that size. Home was larger.
  - Documents is in front in List. Home behind it has Trip Plan.md selected in Columns. OS will check New Window with two windows during a later test PC session.
- 2026-12-29T08:50Z Image 24 reached main in 9f1333da64 with desktop 68 (fbf812412d). Asked OS to check New Window through Command-Space and Command-? with Documents in front of Home. Each new window should start in Documents with nothing selected. The original selection and Home should stay unchanged.
  - The image’s own main run is 52484587034. The separate menu bar check requires desktop 69.
- 2026-12-29T08:50Z blocked: OS has the launcher and shortcut-list steps for the next installed image 24 session. Check the menu bar on desktop 69 or later (T2369).
- 2026-12-29T10:28Z OS found Ctrl+N in a disk folder opened Home in the T2031 rehearsal. D556 also applies to a volume. Fix this on the Files integration branch in T2031 and check the new window has its own selection and history.
- 2026-12-29T10:36Z New Window in an external folder is fixed in e59dbbe24f on kit/t2032-files-disks. The two Linux trials in T2031 passed Ctrl+N, independent selection, Ctrl+W and the saved Home rows with a test card. Verify the same actions after desktop 72 reaches an installed image.
- 2026-12-29T10:43Z On the test PC with image 24: New Window, from the launcher and from the list of shortcuts, opens the folder in front with nothing selected; the first window keeps its selected file. The restart's part of the last item was not tried.
- 2026-12-29T10:46Z unblocked: The installed launcher and shortcut-list checks passed on image 24. The independent menu bar check stays in T2369.
- 2026-12-29T10:46Z I compared the two before-and-after pairs on image 24. The launcher and shortcut list each opened Documents with nothing selected, leaving the original file selected. The larger new window hid Home completely at the same top-left corner. T2589 tracks desktop placement.
  - Restart was checked separately. On the installed desktop, Documents and Downloads returned once each with their original sizes and positions. Images 22 and 23 confirmed both selections and relative order. The Linux tests also cover unknown and repeated placement IDs, delayed offers and closing either window.
- 2026-12-29T10:46Z checked: On restart, restore each known offered window once with its own folder, selection, size and position. Keep an unknown, missing or repeated ID from displacing another. Verify through the installed launcher on the desktop.
- 2026-12-29T10:46Z done

## Result

New Window opens the current folder with no selection. The first browser keeps its selection and history. The Files implementation landed in b34265fc0 and passed its main run on both architectures.
The test PC verified two-window restoration across sign-in and opening the front folder from both the launcher and the shortcut list. The desktop menu is tracked by T2369, overlapping placement by T2589 and external volumes by T2031.
