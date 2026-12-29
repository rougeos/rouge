---
id: T2536
title: Files: remove toolbar Rename button and support inline rename in all views
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-29
updated: 2026-12-29T04:59Z
---

## Goal

Owner feedback from testing Station01 (2026-12-28): 'Files app doesn't need a rename button. It's either through context menu or Enter. Also, renaming changes the view. We need to support renaming in all views.'

Update Files:
- Remove the Rename button from the toolbar (keep Rename in the context menu and on Enter).
- Remove the temporary workaround that switches Icons/Columns to List during rename; wire true inline renaming across Icons, List, and Columns views using Kit's T2382 (already landed on main).

## Done when

- [ ] Toolbar Rename button is removed; renaming works via context menu and Enter
- [ ] Inline renaming works directly in Icons, List, and Columns without switching views
- [ ] Verified in tests and on the running Files app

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
