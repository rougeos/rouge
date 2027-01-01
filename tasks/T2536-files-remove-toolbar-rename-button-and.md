---
id: T2536
title: Files: remove toolbar Rename button and support inline rename in all views
status: done
owner: apps-coordinator
area: apps
created: 2026-12-29
updated: 2026-12-30T14:28Z
---

## Goal

Owner feedback from testing Station01 (2026-12-28): 'Files app doesn't need a rename button. It's either through context menu or Enter. Also, renaming changes the view. We need to support renaming in all views.'

Update Files:
- Remove the Rename button from the toolbar (keep Rename in the context menu and on Enter).
- Remove the temporary workaround that switches Icons/Columns to List during rename; wire true inline renaming across Icons, List, and Columns views using Kit's T2382 (already landed on main).

## Done when

- [x] Toolbar Rename button is removed; renaming works via context menu and Enter
- [x] Inline renaming works directly in Icons, List, and Columns without switching views
- [x] Verified in tests and on the running Files app

## Log

- 2026-12-29T04:45Z started: Check the installed version and the three views on main. Trace the sidebar button separately in T875.
- 2026-12-29T04:45Z Desktop 66 (a936014a4d, T775) already edits the name inside all three views. The toolbar still has Rename. Enter is bound to file.rename. There is no item context menu in the installed Files source.
  - Kit’s Table supports menus by row. The List used for Columns and the IconGrid used for Large Icons need the same handling, so a secondary press on a different item cannot rename the old selection.
- 2026-12-29T04:46Z Kit confirmed T2539 for List and IconGrid with the Table API. Use the key of the item whose menu was opened, including an item outside the selection.
  - OS confirmed that image 22 has desktop a9c965b042, before inline Rename. Image 23 is the first to include it (d3b0f05777). OS will check the installed Enter, Escape and Return when the test PC is available. The menu change needs a later image.
- 2026-12-29T04:48Z The Files test still clicked toolbar Rename after cancelling a conflict. I am changing that step and the two Documents saves to open the menu on an unselected file, keeping the Enter and Escape checks in each view.
- 2026-12-29T04:48Z The edit request requires a saved, single selection. The context menu will select its target only on Rename, then bind the edit to that selection and the original folder listing.
- 2026-12-29T04:49Z Removed Rename from the toolbar and File menu. Enter and the new item menu now share the inline editor in List, Large Icons and the current column. The menu closes if the displayed folder listing changes.
- 2026-12-29T04:49Z Files Home now tests right-click Rename on an unselected file in List, Columns in Documents, and Large Icons. Each checks the toolbar, focused inline draft, selected view and both files after save.
  - Each menu and editor has a picture and accessibility tree. Enter and Escape are still exercised in all three views.
  - Python syntax and git diff --check passed. Linux execution awaits the combined branch with T2539.
- 2026-12-29T04:50Z Added tests for the item under the pointer, blank space, links, multiple items and active edits in all three views. A keyboard menu test dismisses the menu and then changes folders to one with the same file name.
  - The changes pass git diff --check. The Apps coordinator is running the application checks.
- 2026-12-29T04:51Z The coordinator reports 31 tests passed. Files source and focused tests are ready for integration with T2539. Running Files in Linux remains with the coordinator.
- 2026-12-29T04:53Z Signed 7cdda0fc6d on kit/t498-menu-pages, after Kit 13caed974a. Both entry points share the inline editor. The file menu and toolbar no longer offer Rename.
  - Types and 31 local Files checks passed. The combined branch with T498 is on arm64 (52452020359) and x86_64 (52452041883). Check all three menus and the subsequent edit against the captured pictures.
- 2026-12-29T04:58Z The full Files suite found one failure on macOS and arm64 Linux. The test sent action zero for selection. The new menu now uses zero, and the row publishes separate Press and Open actions.
  - The test reads those actions from the rendered row. All 15 table tests passed locally. Rechecking both Linux architectures, including real pointer actions.
- 2026-12-29T04:59Z Signed b9db2a3b53 fixes the test. The full local Files run passed 744, with 100 skipped. Checking menu, inline editing and restore in Linux jobs 52452858110 and 52452885009.
- 2026-12-29T05:07Z Arm64 52452858110 passed 844 Files tests with one skip. All three views kept the edit in place and changed only the targeted file. The pictures show Rename with Enter and the current view selected.
  - Restore was unjudged because the runner lacked libudev development files. Retrying with Kit’s compositor dependencies in 52453974343 and 52453985837.
- 2026-12-29T05:14Z The x86_64 run 52452885009 matched arm64. All 146 Files behavior checks that ran passed on each. I compared the menus and focused editor pictures for List, Columns and Icons. The two List pictures differ in file timestamps.
  - The x86_64 job also lacked compositor libraries. The two-window restart check remains outstanding.
- 2026-12-29T05:14Z checked: Toolbar Rename button is removed; renaming works via context menu and Enter
- 2026-12-29T05:14Z checked: Inline renaming works directly in Icons, List, and Columns without switching views
- 2026-12-29T05:19Z With the compositor dependencies installed in the job, arm64 52453974343 passed all ten restore checks and the 146 other Files checks. The command took 509 seconds. Awaiting x86_64.
- 2026-12-29T05:22Z x86_64 52453985837 passed the same 156 Files checks as arm64, including ten for restoring windows. The command took 768 seconds. I checked the menu and edit pictures for all views. Both jobs passed 844 Files unit tests and skipped the conditional icon test for a missing helper.
  - Handed 7cdda0fc6d and b9db2a3b53 to Kit after T2539. Image 23 includes the earlier inline editor from T775. It predates this menu change.
- 2026-12-29T05:22Z blocked: Waiting for Kit to include the menu change in desktop 70 and OS to install a containing image for the final Rename check.
- 2026-12-29T05:24Z The one test skipped by Linux runs only on macOS. I ran the 22 picture-reader tests again at 4266e8b6f2 on macOS. All passed, including the fallback icon without a helper.
- 2026-12-29T06:14Z Joined into kit/joint-70 behind the menus of lists and grids (T2539); Files' own tests of the table and of editing names pass there.
- 2026-12-29T06:16Z Compared the Files tree in kit/joint-70 at a27ef65c8a with reviewed b9db2a3b53. They match.
  - Kit recommends full paths for row keys. Files uses names within a folder and closes the menu when its listing changes. The editor also checks the current path and snapshot.
  - The same-name folder switch test covers List. Check it in Large Icons and Columns as well, including a delayed press on the old item.
- 2026-12-29T06:16Z blocked: Waiting for desktop 70 to land and for an installed image with the item menu. Verify Rename in all three views and switching between folders with the same file name.
- 2026-12-29T07:24Z Image 23 has desktop 67. OS confirmed Return and Escape in the earlier inline editor in all three views. It predates the menu and toolbar changes. T776 covers the separate sidebar focus check.
- 2026-12-29T09:55Z Desktop 70 landed on main at 321a7949e8, including 9ecd629438. Compared apps with bd4afefdff. The tested Files tree is unchanged. T2539’s second check now records the shared controls and handoff.
- 2026-12-29T09:55Z blocked: Waiting for image 26 with desktop 70 to verify Rename from the item menu in each view and after switching between folders with the same file name.
- 2026-12-29T14:19Z blocked: OS moved the installed trial to image 27 with desktop 71. Verify Rename from the item menu in all three views, including a switch between folders with the same file name.
- 2026-12-29T18:15Z blocked: Images 27 and 28 landed together. On the test PC with desktop 72, check Rename from the item menu in Large Icons, List and Columns, then switch between two folders with an identically named file.
- 2026-12-30T07:58Z blocked: OS will check Files after Settings on the test PC with image 31. Check Rename from the item menu in Large Icons, List and Columns. Switch between two folders with identically named files and verify that only the intended file changes.
- 2026-12-30T14:26Z Seen on the test PC with image 31 (desktop 77): this part of the visit list passes. What is left open went to the apps coordinator.
- 2026-12-30T14:28Z unblocked: OS completed the image 31 visit. I checked the Files pictures against D560, the earlier 156 behavior checks per architecture and the code on main at 9ecd629438.
- 2026-12-30T14:28Z On desktop 77 the item menu opened an inline field in List, Columns and Large Icons. Escape preserved the filename. With the same name in two folders, Return renamed only the file in the second folder, preserved its extension and returned focus to the row. The first folder kept its file.
- 2026-12-30T14:28Z checked: Verified in tests and on the running Files app
- 2026-12-30T14:28Z done

## Result

Rename starts from the item menu or Return and keeps the current view. The toolbar no longer has a Rename button.

Verified on both Linux architectures and on the installed Files app on image 31. The field uses the displayed name and preserves a hidden extension on an ordinary rename.
