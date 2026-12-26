# Apps working plan

Start with the parts that other apps need to work. A risk of losing a document takes priority. The [board](14-task-board.md) tracks individual results. The [earlier plan](apps-work-log.md) preserves the investigations and measurements through T1406 on 24 December.

T1453 checked both image recipes and the current source. Files opens the read-only Home browser. The other apps below are still in development. A controller working with an installed service is one step toward a running window.

## 26 December review (T1625)

1. **Protect work on disk.** Write each transfer to SQLite before the engine runs it. Derive open windows, their sidebar widths and transfer status from the database. T1637 landed the request and the separate claim in c2ec25a2f. T1682 landed in 657851192. Windows read the same committed progress and uncertain results. T1689 shows the two locations after an interruption (T881). Keep uncertain outcomes available without assuming a transfer can resume. OS T1632 found that a reserve file can lose the freed space to a competing writer. Review a separate preallocated database for window state (Q538, T1207). Keep transfer records in backed-up data. Kit T1694 covers the crash on a full account. T1695 confirmed that a refused claim starts no work and an unsaved result stays uncertain.
2. **Recheck what has already shipped.** T1624 landed Kit’s approved 24 point Files rows (T642) with T1446, T1462 and T1472. Check the installed window at the new height. Files now gives its first new window the placement ID of the one closed last, independently of the folder (022b60835, T1490, D245). T1706 confirmed that the installed browser reopened at the same size and position on the test PC (T1711). It opened Home again after closing in Documents. The current launcher opens one browser. T1709 adds New Window and covers both close orders and the restore of two windows. T1720 landed in 657851192. Files stores each window’s view and sidebar width and gives a new browser the choices from the last active one (D530). Kit’s T1715 fix refused a delayed Open reply after the original window closed in the Apps replay. T1713 checks which window has drawn the selected row. OS T1704 updates the installed checks for Kit’s database lock. T1684 landed with T1509 in 4f3325d13. On restart Files opens the first known folder in its saved place. The T1748 trial restored two saved browsers independently. In T1750 only the browser that received the request could confirm showing the item. Check focus and the selected row on the installed desktop. T1678 needs the desktop to confirm when a saved window can no longer be offered (T426, T1509). The navigation tests now wait for a visible listing (T1532). Back and Forward now restore a highlight by name and kind (657851192, T1052, T1428). Recheck the item separately before an action. T1648 landed the watch fix in c2ec25a2f. The original timeout on a busy Mac remains unexplained.
3. **Fix the active previews.** Redesign T797 around one transfer, its speed and a dock at the foot of the sidebar. Use the shared progress bar from T804 on the next iteration. Trace the small-image, Fit and scrollbar motion problems before adding the four Preview menu commands (T643, T1120). The revised Onboarding preview (T497) awaits review. Route common components to Kit.
4. **Apply the answers to the other designs.** T496 uses one editor. T506 keeps focus out of Search after Quit and T1148 adds individual launches. Revisit card spacing and discovery in the Store (T508). The owner has the naming comparison in T1667. Group installed programs, data and shared runtimes under Apps in Settings (T802), with a separate breakdown per app.
5. **Check the remaining Files designs.** Compare explicit actions for Rename and Open With (T634, T644) with Kit’s new second choice (T1664), adjust Quick Look’s bar (T650), and compare a side panel with the compact file dialog (T659). Check the app actions, grid, columns and name alignment (T771, T775, T1133). Kit T1670 covers the row under the pointer. The first column alignment in T1133 matches Kit T1671 on main. Review T866 with Kit’s empty state.
6. **Follow the platform changes.** Check each app against Kit’s 24 December changes (T1517). Land the Files test fix with Kit (T1754). All five warnings about pending updates disappeared on both Linux architectures. Give Kit the first browser window’s requirements (T503). Review the common command proposal for Files, Preview and Notes (T1613, T747). Plan document signatures (T1610) after viewing. T745 will use one PC installer download. OS provides the manifest and stick verification.
7. **Reports.** The [24 December](../reports/2026-12-24/apps.md) and [25 December](../reports/2026-12-25/apps.md) reports are back on the board (T1328, T1623).

## Order of work

1. **Make Open and Save work across apps.** Files already browses Home. Connect its chooser (T659) to the system route (T935) after design review. Show a choice of read or save access only when the caller offers it (Kit T1718). A selection can outlive an earlier reading of its files (T1741). T1746 checked writability on held regular files on Linux. Recheck the selection at confirmation and leave access to the portal. Check links (T943), confirmation while a window is appearing (T948) and Quick Look for the selection (T650). Test with a second installed app. Accept a matching current document on the first grant (D532, T929). T1082 covers documents at risk when an app saves to a temporary Home through its own dialog.
   - Keep the draft if another window moves its folder. Follow a newly created folder only if its identity still matches (T1412, T1414).
   - T1431 and T1432 check the whole selection against the current folder. T1434 covers a save after dispatch.
   - In T1458 the chosen viewer received both documents in order, in one launch. Check sandboxed access separately.
   - In T1460 both viewers received their documents, but a separate account metadata check failed. T1464 found changes during idle startup only. The earlier difference remains unidentified.
   - T1440 checks overlapping Open and Save requests on a private test bus before any window is shown.
   - In T1423 the installed browser on x86_64 refused a mixed request without changing folders. The first frame took 201 ms at the median. The log did not record its contents.
   - T1438 separates the renderer label from the first correct folder listing. Measure when the intended entries actually appear.
2. **Prove the app lifecycle on the image.** Prioritize installation and management across Store, Settings and Files (T118). The installed read-only check (T1330) and the Store controller’s Install, Update and Remove trial (T1349, OS T1335) passed on both architectures. Compare what starts, what remains on disk and what each app reports. Keep the five apps below moving together while designs are under review.
   - T1415 covered a fresh arm64 guest. The accounts job covered x86_64. Check the Store window separately.
   - In T1418 an app reopened its data after reinstalling from the same source. While the app was absent the installed list was empty. Files and Settings need the retained data record from OS T770.
   - T1430 compares Settings’ app storage report with the uninstall and reinstall observations, including incomplete inventories.
   - T1443 confirmed that an update can leave the old build open. Check the current installed list to see whether the old build has exited.
   - The Store page rereads installed versions on return (T1375). OS T1448 and Kit T1527 landed in 1b2ba2d48. The detail controller now checks which builds remain open before recommending a restart (T1445, T1652, 4995895dc). A missing reading cannot confirm that an app closed. In T1745 two Store controllers on the installed arm64 service cleared restart advice within 307 ms of asking the old build to quit. The completed job retained its original answer. Check the packaged window separately.
3. **Make file operations recoverable.** T1405 reproduced a false move confirmation after a second window moved the containing folder. Check the progress controls and competing operations below before exposing them in the browser.
   - T1409 checks whether a completed move arrived at its original destination before reporting success. Keep an uncertain result visible without trying the move again.
   - T1411 checks where a regular copy finished if its destination folder moved. Count the written bytes once and keep the original.
   - In T1447 the short arm64 copies completed before a rate could be measured. Use T914’s slow-volume samples for comparison.
   - T1461 reproduced an understated rate after a stall. T1462 keeps the first count after the stall in the shared meter.
   - In T1471 two copies averaged 9.787 MiB/s together. Every 100 ms reading showed zero or no estimate. Kit T1474 tracks the 19.78 s gap between reports.
   - T1478 checks whether stopping one of two copies leaves both originals and reports the correct result for each destination.
   - T1480 distinguishes a pending Stop request from a confirmed stop or a skipped conflict. Keep the other copy’s rate visible.
   - T1481 kept Skip distinct from Stop after reopening the database. Show both outcomes alongside the other transfer’s speed in T1480.
   - T1451 found no private Trash on the current account layout. Retry Put Back and the name conflict after OS T783 switches new accounts.
4. **Finish viewing and delivery.** Quick Look comes before the separate Preview window. Open an image and a PDF from Files and prove read-only access on the installed system. Check the same launch after closing every window.
   - T1413 traces the current Preview package after the last window closes. Open one picture at a time and check the second launch.
   - T1463 verified selection through decode on the installed arm64 helper. Measure time to visible pixels separately.
   - T1417 prepares a read-only Preview package for an image trial without generating its entry point or choosing how concurrent documents open.
   - In T1419 the package’s controller read both JPEG and PNG with the real system decoders on arm64. The window host was simulated.
   - T1422 targets the extension built with the image and compares the result with the earlier example package.
   - T1436 builds the image trial using the viewer and Kit together at the image revision. The new placement option stays with T1367.
5. **Build the next shared facilities.** Try independent Settings rows (T398, Q208) and settle the [shared data design](19-adapters.md) before a second app needs the same library or account. Keep the [app list](17-first-party-apps.md) as the source of platform commitments.

## Starting points from T387

The owner chose [five parallel starts](../decisions/D515-first-apps-in-parallel.md). An approved screen still needs its live controller, an installed launch and a check of what appears.

- **Store (T508).** Search a catalog with thousands of entries, explain access on the app page and show when an update will run (T851). Keep the automatic update setting in Settings (T852). Refresh the SQLite search index in the background (D538, T892). T1721 found 3,429 shared results on a public catalog. Streaming used much less memory but also offered a developer base as an app. Reading in batches with AppStream 1.1.6 matched its full results at about 25 MiB (T1723). The helper choice is in T1003. Keep the last complete page searchable while its source is still valid (T1697, T1725). Check the latest inventory before showing saved results or accepting a press (T1727). Share one local read with T1652 when a source changes (T1728). T1760 matched 395 pages in two languages. Check the combined change on Linux after OS T1707 and Kit build 31 land.
  - T1761 changed a source’s address on the installed service. Its old listings and both icons stayed on disk until refresh. Check that the current source supplied the catalog before reading it or using saved results (OS T1765, Apps T1766). Keep other verified sources available. Compare the open folder with the latest List before publication (T1719). The system’s daily update check leaves catalogs alone. Two test windows shared one background refresh when a catalog’s origin was unknown or had changed (T1767). Searches did not retry a failed refresh. Recheck on the installed service after T1765 lands.
  - Kit T1699 covers a missed background change when a local write follows. Verify direct screenshot loading before moving it to a registry endpoint (T893). The Update Now controller landed in c2ec25a2f. T1708 confirmed that Update Now took over one existing automatic update on the arm64 service. T508 iteration 4 shows how to take over a running update (T1338). Ask first if apps need to close.
  - T1470 traces a search and selected app on return while the catalog changes.
  - T1472 binds a press to the exact result in the current search. Use the selected source for the page even when another source offers the same app.
- **Settings (T498).** Connect battery, power and updates to the T372 layout. Follow the two idle sleep times for battery and mains power (D430, T1751). Send only the edited duration. Reread both values, since the service can restore the other from the image if it cannot use the saved pair. Two windows reconnected to a test service in about a second without repeating the edit (T1763). Check the installed service after T372 review. Use the desktop’s notification answer in Settings (T1743, Kit T1744, OS T1733). If the answer changed after the page opened, read it again. A running app can retain file access until it quits. Show the remaining access separately from a saved preference. Check defaults reached from Files (T645) and a viewer replaced during a choice (T1291, Kit T1290).
  - The update preference survived two fresh Settings readers on arm64 (T1450). Check x86_64 and the visible control after design approval.
  - T1454 confirmed the saved viewer in Files and Settings across three processes on arm64. Clearing the choice remains untested.
  - T1475 checks how Files and Settings handle the preferred viewer disappearing and returning.
  - For Storage (T802, T1129), use the account report from OS T803 through Kit T1379. Show what is available now and what apps, files and users take up. Keep incomplete figures visible. Count shared app data once and require evidence that a named app owns it (T1404). T1115 asks what an administrator can see.
  - T1398 covers one folder. The nested Large Files trial (T1407) is on hold. Kit T1041 supplies the Show in Files protocol. T1710 connected the Files session to it in 657851192. The six Show in Files checks passed on both Linux targets. Use a test requester to check the front window and selected row on the first installed image with the Files change. Compare both identities and confirm the selected row after presentation. With two windows, we need to know which one drew the row (Kit T1713).
- **Task Manager (T506).** Compare live CPU and memory with session counters on the image (T961, OS T853). Expand an app to quit a single copy or use the group action with a count (T1148). Kit provides the launch information and actions (T1151) and the disclosure in Table (T1661).
  - T1449 verified the CPU and memory readings on arm64. Check x86_64 and the installed window. A silent poll can separate two visible updates.
  - In T1459 the running app stayed visible under its ID after Files removed it. Check search when its displayed name changes.
  - T1469 traces the selected app through a search, removal and exit.
- **Notes (T496).** Reopen the local library and preserve an edit through selection changes and rejected writes (T970, T978). Defer a second recovery file (T977).
  - T1476 compares manual Retry with the T1289 final save after a second editor changes the same note.
  - T1477 checks the original text before retrying a rejected draft, even if a replacement reused its ID and revision.
- **Cosmos (T503).** Plan a standalone browser download alongside Apple ecosystem support (D544, T1663). Review Kit’s web view proposal (T1656, T1658) against the first window. Open a page, follow a link and return using the same tab. Keep the navigation state independent of the choice between side and top tabs. Compare the two layouts with the owner and record support on Linux, macOS and Windows (D69).
- **Onboarding (T497).** Derive progress from saved answers and explicit skips. Use [the computer’s answers](../os/docs/computer-answers.md) for language, keyboard, time zone and name. A missing list leaves progress unknown. Check a restart while an answer is being edited.
  - In the USB installer trial (T1561, T1758), a lost reply to Start left the installation running. Watch could still show a previous success. Rejoin Watch and match the plan before offering restart. Never repeat Start automatically. A changed disk needs a new choice and confirmation. Use the service’s disk minimum (T1759).
  - The stick runs offline. On first start, apply supported accessibility choices immediately. Show the imported language, keyboard, time zone and accessibility choices for confirmation (T1757). Ask for the computer name on the installed system. Offer a network or Continue offline before the first account.
  - T1467 kept a saved setup draft separate from newer Settings choices. Read the defaults again on return and ignore replies from an earlier visit.

## Files and Preview

- **Browse.** Keep large icons on a sorted grid with no free placement, alongside List and Columns (T775, T776, T1126). Load details on demand. Check an edit during a full sort (T1133, T1403). Keep the view per window (D530). Sort order remains open (T637). List now shows visible thumbnails after the first listing (657851192, T524, Kit T642). The cache is still in memory.
  - T1466 confirmed the current size and date when one of two readers returns. T1403 covers the separate trial of sorting every row.
  - In 12,000 files a burst left eight sizes stale. Listening for changed names corrected all eight in 200 ms (T1479). T1726 repeated the burst with two readers in 130 ms. One notification for a file with two names updated both. Integrate this after the List review.
  - T1424 follows the selected row, its details and pending actions when a second browser replaces the current folder.
  - T1427 keeps Open on the displayed folder until a replacement listing arrives.
  - T1428 and T1052 keep a matching name and kind in an open window. D517 governs reopening.
  - T1425 checked thumbnail sizes with the image’s JPEG and PNG readers while Quick Look held the selected picture. T1703 followed the mounted List through the image’s decoder. At 1× and 2× the first correct thumbnail arrived in 80–83 ms from mount. T1736 checks the installed List on the first image that includes T524, alongside T1710.
  - T1433 measures the proposed 32 MiB thumbnail allowance as browsing switches between all three sizes.
  - T1437 checks the original before cached pixels reach a row. T1735 adds reuse after sign-out in Files’ own cache (D513, D533). Compare 32 MiB and 100 MB across all three views before choosing the budget (T1742).
  - T1439 measures outstanding pixel buffers when two windows keep scrolling while the thumbnail store is slow.
  - T1442 checks that leaving a folder releases the original even when a thumbnail lookup has yet to answer.
- **Navigate and edit.** Follow standard folders (T658), let people replace sidebar favorites (T1690), preserve sidebar width (T875), recover from a failed listing (T866) and check the installed assistive reader (T1105). Review creating and renaming folders (T634) and Open With (T644). T1207 covers a window whose position in Home cannot be saved.
- **Manage apps.** Before moving an app to Trash, offer to keep or delete its data (T771). The current service keeps data. Require OS T770 and Kit T1331 before offering deletion. Check that an authorized recovery copy stays on its original open file (T1155).
  - T1444 checks what the removal question can rely on when the installed version changes while an older copy is open.
  - T1446 separates support for removing data from a missing size. Keep both choices explicit when the service supports them.
  - T1452 follows an installed test app from its Files row to its first start. Compare the accepted request with evidence from the app.
  - In T1456 Remove App Only removed the installed entry. The app stayed open and both it and a later reinstall read the saved document.
- **Copy and move.** Show measured speeds in collapsed, grouped and separate views (T797, T1153). Keep unfinished work reachable after the last browser closes (T856, Kit T820). Persist transfer requests (T881) and show a folder by its requested name immediately (T1163). Review stopping partway (T1170) and the original after moving across disks (T1297).
  - T1410 shows a completed move whose destination has changed or could not be confirmed. Preserve the speed of the other transfers.
  - T1416 shows a completed copy alongside those moves and keeps the active transfer rates visible in every view.
  - T1420 follows those warnings through the queue when the last browser closes or a transfer moves to its own window.
  - T1421 keeps a completed warning visible after the last browser closes. Closing the result leaves transfers in other windows alone.
- **Preview (T103).** The first image window is on main. Check motion and gestures in the approved layout (T643, T1120) and try a square limit for fitting the first PDF page in a new window (T685). Verify the installed viewer grant (T844), runtime (T1017) and PDF delivery (T701).

## Shared checks

- T1426 landed fourteen Files, Store and Settings changes on the existing framework. T1373 and T1367 verified Preview’s placement request on main in 604d05e9f. A desktop restart remains separate.
- T1408 covered 57 entries across 18 registered designs. When adopting T524, T658, T659, T771, T866, T875 or T1133, keep the current Files launcher. Their earlier launchers lack the desktop placement ID. T1363 handles single-line names in both directions.
- T1388 verified the Settings calculation (T1384) on Kit’s published storage types (T1379). T1129 replayed nine generated OS answers through Kit and two Settings readers. OS T803 landed in 1b2ba2d48. On the test PC, the installed helper reported all seven amounts for an administrator. Check the live Settings view after T802, including partial results and the loss of administrator detail.
- T1435 landed in efb00ccaa. Open refuses stale rows (T1427, T1432). Thumbnail reads check the original, saves stay bounded and switching folders releases the original (T1437, T1439, T1442). The image still needs the Open fix.
- T1446 keeps app data on the current service. Only offer both choices when the sender supports them. T1462 and T1472 landed alongside it in 0fbfabbdb.
- T1429 measures what completed Apps trials have left on disk and which temporary copies can go.
  - T1455 recovered 875 MiB. Keep the sealed disk and the evidence. Retire a test copy only after verification.
  - T1468 recovered another 651 MiB and verified all five replays. The failed viewer trial is preserved.
  - T1473 retired three worktrees after confirming all three changes on main. All design sources remain.
- For each build read both Linux results and compare the app sources on main. Recheck [existing work](apps-review-2026-12-23.md) against [Kit changes](../kit/docs/changes.md). Repeat performance and organization reviews weekly (T717, T718). T1328 covers the 24 December report.
  - T1457 traced 52 examples in 18 current previews. Keep the local source edits with each preview, especially T524 and T659.
  - T1465 revisits [the four priority issues](apps-review-2026-12-24.md) and identifies which controls people can use on the image.

## Later work

The [productivity suite](17-first-party-apps.md#productivity-suite) adds a word processor, a spreadsheet editor and a presentation app (T1635). Before choosing default formats, test whether editing and saving DOCX, XLSX and PPTX preserves the rest of each file (T1636, Q536). Generated examples caught the loss of a repeating table header, a formula and a link to speaker notes. A real edit in each application is still needed. The order among these three apps is open.

Start the video player with [local playback](17-first-party-apps.md#video-player) (T504). Kit’s first example should open a read-only document and keep sound and picture together through pause and seek (T1749). Then explore connecting to Plex or Jellyfin to browse a library (T1685). While playback waits for Kit, use sample libraries to check what happens when two servers have the same titles or someone switches accounts. Keep local files usable offline.

Coordinate Terminal with development environments (T507, T742), the agent manager with usage reporting and system actions (T746–T748), and the bootable USB tool with OS (T745). See the [original starting points](apps-work-log.md#starting-points-from-t387) for the remaining apps. Confirm the com.rougeos namespace before release ([D227](../decisions/D227-app-ids-under-com-rougeos.md)).
