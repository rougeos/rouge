---
id: T776
title: Files — Browse a folder hierarchy in adjacent columns
status: done
owner: Files columns agent
area: apps
created: 2026-12-23
updated: 2027-01-01T16:21Z
parent: T775
---

## Goal

Use the current path and selected item to show adjacent folder columns. For the design round, start from generated data in Files. Coordinate the common view switch and sample with the Files actions agent.

Keep every column tied to the same directory and navigation model as list and icons. Track the active column and the selected path. Switching to an ancestor must discard any obsolete descendants.

## Done when

- [x] Give the shared design sample a columns view with parent folders, child contents, file selection, long names and a narrow window. Preserve the original full names and keys.
- [x] Connect to the real directory cache. Check movement between columns, Back and Forward, disappeared or replaced folders, partial reads, focus and keyboard navigation after design approval.
- [x] Review with the other views and land on verified Linux results. No separate saved copy of the file hierarchy.

## Log

- 2026-12-23T11:55Z started: Coordinating the shared generated sample and navigation with T775. Exploring adjacent Kit lists for parent folders, current files and a selected child with keyboard navigation.
- 2026-12-23T11:58Z Agreed on the same T775 sample, 9e2d8aa29, and common path, rows, selection and visit props. Columns use the same sorting, icons, and generated useFolder data as the other views.
  - Kit confirmed an adjacent List per folder under a horizontal scroller. T779 covers bringing a panel into view and putting keyboard focus on the list inside it. The next pane should reveal without stealing focus when a user moves through the parent.
- 2026-12-23T12:02Z Handed the two column components to T775. The first draw clipped the active listing at the 680 pt minimum width. A 235 pt pane fits two complete columns there, and the selected name wraps in the details pane. Generated image pixels and full names come from the shared sample.
  - Typecheck and offscreen light and dark 1× draws used the matching Kit host. Up, Down and Tab use the built-in list behavior. Left and Right need T779 to focus an adjacent list. Additional Mac checks are paused for memory pressure. Asked T775 to include 2× with its coordinated review.
- 2026-12-23T12:02Z T775 has the two column components in the joint sample. Coordinating the 2× draw there so both teams review the same window and only one process draws it.
- 2026-12-23T12:04Z The T775 agent drew the shared image, nested folder and narrow selected file at 1× and 2×. I reviewed the nested 1× window and the narrow 2× dark window. The generated file appears with its full name and the sibling byte names remain distinct.
- 2026-12-23T12:04Z checked: Give the shared design sample a columns view with parent folders, child contents, file selection, long names and a narrow window. Preserve the original full names and keys.
- 2026-12-23T12:06Z A separate keyboard patch typechecked with the T779 draft on 2310ebc42. Left visits the enclosing list with the folder still selected. Right enters a selected folder and gives that list focus. Ordinary selection reveals the next pane without taking focus. The first scratch combination mixed slider revisions. Retrying with the matching Kit components resolved it.
  - The shared T775 design keeps its existing host and fixed-width reveal until the Kit build supports these calls. No live keyboard run or implementation checks.
- 2026-12-23T12:13Z blocked: The design is in T775 for review. T779 covers moving focus between columns. T789 is advancing the shared folder cache and history independently.
- 2026-12-23T13:24Z T789 landed in e109d8483. Use useFolderColumn for neighbors and the browser rows for the active folder. All views share the same exact keys and history. The visible integration still awaits the design and focus work.
- 2026-12-23T16:18Z Kit T779 landed on main at 46d500b7d. Use native.reveal for ordinary selection and native.focusFirst for Right into the next list. Where navigation awaited a folder, request focus in the layout effect after it mounts. T775 still awaits design review.
- 2026-12-23T16:25Z unblocked
- 2026-12-23T16:25Z The Kit focus and reveal calls are now on main. Refresh the separate keyboard draft against the published interface. The displayed T775 sample stays as reviewed so far. Live navigation checks wait for agreement on the design.
- 2026-12-23T16:28Z The saved draft requests focus before knowing which visit committed. T789 also checks the real cache snapshot, which the old useFolder design fake does not supply.
  - Rehearsing the small columns change separately against the signed sample and current Kit definitions. No change to the review target.
- 2026-12-23T16:30Z The isolated column components typecheck against main a671dbeed. Neighbor presses and ancestor navigation use T789. The active pane uses the browser’s existing rows and title.
  - The signed T775 sample keeps private navigation and a generated useFolder. It needs the current get and stable snapshot identities. The old T777 overlay also conflicts with current Kit in index.ts and selectable.ts. Keeping these separate from the columns patch.
- 2026-12-23T16:32Z Prepared separate private diffs for the three column components and the generated sample caller. Both apply to 0b666cabb in scratch. The columns and imports pass the focused TypeScript check against main. No new Kit interface is needed for the columns.
  - The full sample check reports just the missing IconGrid export and its callback type. Kit needs a current T777 candidate preserving controlled selection and Space. No drawing or live checks. Recheck focus through role changes, rejected visits, missing or replaced folders and rapid navigation after design approval.
- 2026-12-23T16:32Z blocked: The combined T775 design awaits owner review. Live checks and integration need that agreement and a compatible Kit T777 grid.
- 2026-12-23T16:32Z Reviewed the column draft and asked Kit for a current IconGrid that keeps Space available for Quick Look and preserves the shared cursor behavior. The current sample remains unchanged.
- 2026-12-23T16:35Z Kit supplied 985fe5e3f on kit/t777-grid-main, against 107c9540d. Its changes are confined to the components package. The independent sample can now try all three modes with the current cursor and Space handling. Keep the accent selection across views.
- 2026-12-23T16:39Z unblocked
- 2026-12-23T16:39Z Resuming only the isolated sample typecheck against T777 at 985fe5e3f. Keeping the signed sample and its registration intact.
- 2026-12-23T16:40Z The current T777 candidate 985fe5e3f on 107c9540d resolved both type errors. The complete generated canvas and its imports passed strict TypeScript with the existing two scratch diffs applied unchanged.
  - IconGrid, Table and List explicitly request accent selection. Grid arrows and neighboring column keys live in separate view branches. No rendering or behavior checks, no changes to the registered sample.
- 2026-12-23T16:40Z blocked: The combined T775 design awaits owner approval. Keyboard and focus behavior, navigation through changed folders, rendering and both Linux checks remain open.
- 2026-12-28T12:58Z unblocked: T775 iteration 6 is approved. Connect Columns to the live folder cache on kit/t775-integration.
- 2026-12-28T12:58Z started: Integrating approved Columns with the live active listing, neighboring folder cache and keyboard navigation in the shared T775 worktree.
- 2026-12-28T13:00Z The approved panes use Kit List, which has selection and keyboard controls but no inline editor. Coordinated the temporary List view for Rename with the browser integration.
  - The active pane will take the browser’s rows and exact byte title. Only neighboring panes use useFolderColumn. File details use the same thumbnail queue as List and Large Icons.
- 2026-12-28T13:05Z Wired the approved pane layout and keyboard movement to the browser’s selection and navigation. The active pane reuses its search and sort order. Selecting a file requests its preview through the shared thumbnail queue.
  - A child pane now also checks the listing it came from. An ancestor stays available when the current folder disappears.
- 2026-12-28T13:08Z Three targeted Columns tests passed in the combined worktree through the Apps lock. They exercise real Kit List controls, Files navigation, SQLite state and a directory cache. Additional checks cover slow reads, stale visits and exact byte names.
  - Long paths would otherwise subscribe to every ancestor, beyond the cache’s 16 directory watches. Checking how to keep the visible strip and adjacent navigation responsive.
- 2026-12-28T13:10Z Five focused tests passed, including a 32-level path scrolled back to an early ancestor, one visit for a multiple selection and a late thumbnail arriving after a new choice. Only the end and the area around scrolled panes subscribe to listings.
  - Strict TypeScript and the Kit component and controller structure checks passed. Three related navigation tests passed. One Linux-only desktop byte-name case skipped on macOS. The headless tests assert focus and reveal targets. Native and Linux verification stays with T775.
- 2026-12-28T13:10Z The combined Files suite found a timing issue when the child pane first opens. Its heading is present but the two expected entries have not arrived yet. Checking the real folder reader and the test’s wait for its results.
- 2026-12-28T13:11Z The combined Files suite caught a timing assumption in the first test. The fixture had preloaded Work, but a watch can invalidate that preload before the pane appears.
  - The test now starts cold and waits for current cache entries and the corresponding mounted lists before sending each gesture. Repeating the focused run under the Apps lock.
- 2026-12-28T13:12Z All ten repeats passed under the shared Apps lock, five tests each, including the previously failing directory read. The tests send each navigation gesture once.
- 2026-12-28T13:15Z The combined Files suite passed with 902938700, including the cold folder read. Native focus and selection testing on Linux remains open.
- 2026-12-28T13:17Z blocked: The local integration is in 902938700. Check native focus, live columns and the view switch with T775 after Kit’s grid and editor reach main.
- 2026-12-28T15:15Z Verified the Files tree in Kit 62 on main at 00733f960 matches 902938700. The active folder uses the browser rows. Neighboring columns subscribe to the same directory cache and reject selection from an old listing.
  - In 52317358443 on both architectures, switching to Columns showed the Documents contents. Adding and deleting Plan.md updated the child column. Switching back to List kept Documents selected. The five column tests include keyboard movement and returning to an ancestor when a folder disappears.
- 2026-12-28T15:15Z checked: Review with the other views and land on verified Linux results. No separate saved copy of the file hierarchy.
- 2026-12-28T15:15Z blocked: Check native keyboard focus and interrupted folder reads with T775 on the installed image. T2382 covers editing within columns.
- 2026-12-28T20:14Z The T775 Linux trials 52375985861 and 52375988004 selected Lake in Lake.txt in the current column. A rejected draft stayed in place on a click. Escape and successful Rename both returned focus to the column. The next Up selected Guide.md. Repeat on an installed image with Kit 66.
- 2026-12-28T21:01Z In the installed test PC pictures on 1.20261228.8253, Documents stayed selected in the first column. Its empty folder stayed visible in the next column after signing back in. The other window stayed in Large Icons. Keyboard movement, interrupted reads and inline Rename need separate checks.
- 2026-12-28T21:06Z On the installed desktop with Kit 64, OS confirmed Up and Down changed the selection in Columns. Right on a file left it in place. I checked the selected Trip Plan.md row, the selection count and the matching detail pane before and after toggling the sidebar.
  - The next installed check should press Down immediately after hiding the sidebar from the keyboard. T875 records that sequence in the Linux trial.
- 2026-12-28T21:06Z blocked: Verify interrupted reads and focus in a nested folder on the installed desktop with T775. Include keyboard movement after hiding the sidebar and after inline Rename.
- 2026-12-29T07:24Z On image 23 OS confirmed Return and Escape in Columns. After hiding the sidebar with the toolbar button, focus remained on the button and Down did not select another file.
  - The T2426 check hides the sidebar with Return on its focused divider. That control disappears, so the current column should take focus. Sent the precise steps to OS.
- 2026-12-29T07:24Z blocked: Check Down after Return on the divider and after inline Rename in a nested folder. Check an interrupted folder read on the installed desktop.
- 2026-12-29T07:36Z OS clarified that the pointer pressed the toolbar button in List with nothing selected. This is expected focus behavior. OS will check the focused divider in Columns when the test PC is available again.
- 2026-12-29T07:41Z unblocked: OS reproduced a failure with Return in nested Columns twice on image 23.
- 2026-12-29T07:41Z started: Identify why Return opened Rename while the divider appeared focused. Compare the keyboard event and focus ring with the earlier Linux trial.
- 2026-12-29T07:41Z OS saw Return start Rename twice after Shift-Tab twice from a folder selected in Projects. The focus mark appeared by Favorites. Down moved the sidebar to Home. Check the actual target and command scopes against the combined desktop 70 code.
- 2026-12-29T07:42Z In SplitView the focus order is divider, sidebar, then the columns. From the second column Shift-Tab twice reaches the sidebar. With Projects open it has no selected favorite, so the ring shows at its edge. Down selects Home, matching the test PC pictures.
  - The Files toolbar registers Return for the whole window. That lets the sidebar start Rename on the selected folder. Checking the command scope and one more Shift-Tab to reach the divider.
- 2026-12-29T07:45Z Reproduced with real Kit command scopes and a selected item on desktop 70 sources. Before the change, all three test cases ran Rename with focus in the sidebar, in List, Large Icons and Columns.
  - Desktop 67 and 70 use the same window-wide handler. The older T2426 trial focused the divider directly, skipping both the sidebar and keyboard traversal.
- 2026-12-29T07:45Z The installed check now passes. From column two in Projects, Shift-Tab three times draws a narrow ring around the divider. Return hides the sidebar and returns focus to Read Me.md. Down selects Second.txt in the same folder. I checked all three pictures.
  - Shift-Tab twice reaches Favorites. Return should not start Rename there. The different focus indicators are hard to tell apart.
- 2026-12-29T07:47Z Moved Rename into the existing file listing’s focus scope, leaving the item menu free to rename its own row. All three new regressions now pass. The Linux check walks backward by keyboard to the first column, Favorites and the divider, then checks Return and Down.
  - All 58 focused Files tests, TypeScript and six Kit structure checks passed under the shared Apps lock. Python syntax and git diff checks passed. The Linux keyboard sequence and installed check of the fix remain for integration.
- 2026-12-29T07:49Z I checked the command change and moved the seven Files changes onto the Settings branch for the next pair of Linux trials. T2560 covers the shared Sidebar focus cue when no favorite matches.
- 2026-12-29T07:53Z Signed c36bb889b2 on kit/t2559-permissions. The Linux checks exercise Return in Favorites, hiding the divider and Down in the same folder, followed by Rename in all three views. Running alongside Settings on arm64 (52476494841) and x86_64 (52476507233).
  - Kit expects T2560 in desktop 71. Where nothing matches, Return will choose the first available favorite. This test has Documents selected.
- 2026-12-29T08:03Z The arm64 run passed the Files keyboard sequence and all three context menu checks. It had 847 Files tests pass and one conditional skip. The combined run failed on a separate Settings status assertion.
- 2026-12-29T08:06Z Both Linux trials passed 159 Files behavior checks and 847 Files unit tests each. The one skipped test is specific to macOS. I ran it on the Mac alongside the editing and columns checks, with 56 passes and no skips.
  - Sent c36bb889b2 to Kit for desktop 71 alongside T2560. Both combined trials failed on the same Settings test. No Files sources changed after the two trials.
- 2026-12-29T08:06Z blocked: Waiting for desktop 71 with T2560. On the installed image, verify Return in Favorites, Return on the divider, folder replacement and an interrupted read in Columns.
- 2026-12-29T08:16Z Kit included the Files change in desktop 70 at 25384f9e63. I compared the Files tree at a19c4d6dc9 with the tested Apps branch at 0ef87a333e. They match.
  - The installed check for unintended Rename can proceed on the image with desktop 70. The focus indicator when no favorite matches is separate in T2560.
- 2026-12-29T08:16Z blocked: Waiting for an installed image with desktop 70. Verify Return in Favorites and on the divider, folder replacement and an interrupted read in Columns. Check the focus mark separately when T2560 ships.
- 2026-12-29T08:17Z Checked the additional keyboard observation from image 23 against filesColumns.test.mjs. Right Arrow moved focus into the child column without selecting a row. Down selected its first item. This matches the existing navigation check.
- 2026-12-29T08:57Z Kit has the shared focus change a695858663 ready for desktop 71. With no matching favorite, the first selectable row has the ring. Down, Return and Space choose it. Check this case separately from the installed Rename fix on desktop 70.
- 2026-12-29T09:12Z Desktop 71 candidate 8cb912968a includes T2560 at 25b1e2d5b9. I compared all five sidebar files with a695858663 and the Files tree with 0ef87a333e. Both match. No Apps change is needed.
  - On the installed desktop, start outside Favorites. Check the ring on the first selectable row, then Shift-Tab to the divider. Return should choose a favorite in the first case and hide the sidebar in the second. Neither should rename a file.
- 2026-12-29T09:55Z The Rename scope change d1e0f53deb landed with desktop 70 on main at 321a7949e8. Verified the Files tree against bd4afefdff. The sidebar ring change is separate in desktop 71.
- 2026-12-29T11:02Z The T2560 sidebar change reached main with desktop 71 at 7fa4482bd6. Its five files match a695858663. The Files tree is unchanged from desktop 70. Check the focus ring in a folder outside Favorites once desktop 71 is installed.
- 2026-12-29T11:02Z blocked: Waiting for image 26 to check Return in Favorites and on the divider, folder replacement and interrupted reads in Columns. The ring on the first selectable row needs desktop 71 or later.
- 2026-12-29T14:12Z The T2571 first-row change landed with desktop 72 at 5d1470103d. With no selection the first selectable row is ringed, and Return selects it. Rename stays on a single selected row. OS moved the desktop 71 baseline trial to image 27.
- 2026-12-29T14:12Z blocked: Check Return in Favorites and on the divider, replacement and interrupted reads on image 27. Verify the first selectable row and Rename with desktop 72.
- 2026-12-29T18:15Z blocked: Waiting for image 28 on the test PC. Check Return in Favorites and on the divider, the first selectable row, Rename, replacement of a folder and interrupted reads in Columns.
- 2026-12-29T23:24Z blocked: Waiting for the next test PC session with image 28 or later. Files source is unchanged in image 29. Check Return in Favorites and on the divider, first-row focus, Rename, folder replacement and interrupted reads in Columns.
- 2026-12-30T07:58Z Desktop 75 and 77 have identical Files sources. Both already include the Return fix d1e0f53deb and Kit’s first-row focus change f61af86752. OS scheduled the checks with Settings in one visit after image 31 reaches the test PC.
- 2026-12-30T07:58Z blocked: Waiting for the shared image 31 visit. Check Return in Favorites and on the divider, first-row focus, Rename, folder replacement and interrupted reads in Columns.
- 2026-12-30T14:18Z OS confirmed image 31 passed on its second attempt in 52733309392. The test PC is reserved by OS for the update and checks, including Files after saved answers. Asked for Return in Favorites and on the divider, then keyboard focus after Rename.
- 2026-12-30T14:26Z Seen on the test PC with image 31 (desktop 77): this part of the visit list passes. What is left open went to the apps coordinator.
- 2026-12-30T14:29Z On the image 31 PC, Return on a favorite kept focus there. Return on the divider closed the sidebar and focused the files. Neither renamed the selection. With no selection the first row had a focus ring. Return selected the row and a second Return began editing. Kit’s split view puts the divider before its pane in Tab order.
- 2026-12-30T14:29Z Replacing a nested folder in Columns showed the new contents within two seconds. OS could not interrupt a second read. Keep that case open until a delayed response can be observed after leaving the folder.
- 2026-12-30T14:29Z blocked: Verify that a late read cannot change the active folder or its selection after leaving a nested folder in Columns. The image 31 hardware check covered replacement and keyboard focus.
- 2027-01-01T15:19Z Image 40, x86_64 (runs 53151555182, 53155620894): columns over real folders pass: Right, Down and Left level by level, Back and Forward, a replaced, a vanished and an unreadable folder, live changes. Leaving a 250000-file folder before it was listed, three ways: the late read changed neither folder nor selection.
- 2027-01-01T15:19Z checked: Connect to the real directory cache. Check movement between columns, Back and Forward, disappeared or replaced folders, partial reads, focus and keyboard navigation after design approval.
- 2027-01-01T16:21Z done

## Result

Files shows a folder’s hierarchy in Columns. Seen on an installed image 40 on x86_64: moving between columns, a restored file and a restored folder after signing out, and leaving a nested folder of 250,000 files before it was read, which changed nothing in the next one.
