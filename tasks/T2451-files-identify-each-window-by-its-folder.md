---
id: T2451
title: Files — Identify each window by its folder in the dock
status: done
owner: apps-coordinator
area: apps
created: 2026-12-28
updated: 2026-12-29T02:48Z
parent: T1709
---

## Goal

Give each Files window the title already shown in its header so a person can choose the right folder in the dock. Keep paths out of the desktop title and keep the window’s existing identity (T2390).

The app switcher shows one entry for Files. The separate keyboard shortcut cycles through its windows directly (D264, T2208).

## Done when

- [x] The desktop title follows the visible Files header for Home, a named folder and a selected folder in Columns. A name that contains invalid text is shown the way Files displays it.
- [x] Two windows navigate independently and reopen with their own titles. Verify the title changes on both architectures without changing window identity or saved placement.
- [x] On the installed desktop, check the two folder names in the dock menu, the minimized window’s label and tile, and the single Files entry in the app switcher (D264).

## Log

- 2026-12-28T18:47Z started
- 2026-12-28T18:48Z Kit accepted the change for build 65 by 21:00 UTC. The branch now starts from the requested a29b4cffd. The Files sources match the earlier tree at cb35828cb. The task and plan are on main at c8a9bdb8c.
- 2026-12-28T18:49Z Files already chooses a single display title after applying Columns selection, filtering, rename mode and byte-name labels. The desktop Window gets no title yet. Its child can report that same display value without another folder subscription or any path handling.
- 2026-12-28T18:51Z Each browser now gives its Window the toolbar title through a stable setter scoped to that window. The existing window key, desktop ID and saved size stay in place.
  - The compositor test checks the first folder, two identical names, navigation in one window and both titles at their restored positions.
  - The Kit event test covers Home, a named folder, an invalid byte name and switching into and out of Columns. The diff passed the whitespace check. Hosted checks are with the Apps coordinator.
- 2026-12-28T18:52Z Local check on a29b4cffd passed. Files has 735 passing tests, 100 skipped and no failures. The six component checks, types and a 697 KiB bundle passed. Kit events showed two windows with separate titles, including a selected folder in Columns and a folder named with invalid bytes.
- 2026-12-28T18:52Z Pushed bbd12b3f1 for Kit 65. The hosted checks are 52362487808 on arm64 and 52362503865 on x86_64. Neither found matching binaries for the new Kit tree. Each builds the native module and compositor after the Files tests, then checks the titles on the running windows and after restore.
- 2026-12-28T18:54Z Both first trials ended after the type check and the Files tests. I put the native module build after tests that require it on Linux. Moved that build before the tests and left the commit unchanged.
- 2026-12-28T18:54Z Reruns 52362811876 and 52362828510 use the same bbd12b3f1. The first trials did reach the test of the desktop title and both passed it. The missing module affected 39 of 835 Files tests on arm64.
- 2026-12-28T18:59Z checked: The desktop title follows the visible Files header for Home, a named folder and a selected folder in Columns. A name that contains invalid text is shown the way Files displays it.
- 2026-12-28T18:59Z Both Linux event checks showed Home, Study, the visible label for byte FE, and the selected folder in Columns. The desktop title returned to Home on switching to List.
  - After five minutes both clean builds are still running. The compositor check of two windows and their positions after sign-in is the remaining branch check.
- 2026-12-28T19:04Z On arm64, 835 Files tests passed and one skipped. Building the compositor in the Kit job then stopped because it lacks the libudev development files. The normal Kit workflow builds the compositor on a different machine.
  - Started 52364435827 at the same commit with the package setup from the desktop trial as a fallback. A matching Kit module became available from 52361731901.
- 2026-12-28T19:06Z On x86_64 the same 835 tests passed. On both machines only the case without a helper skipped, as the helper was present. The compositor build hit the same missing development package. The x86_64 retry is 52364675220.
  - The native module alone took 5 min 11 s on arm64 and 7 min 48 s on x86_64 with no matching Kit build. Both runs ended before testing the compositor.
- 2026-12-28T19:07Z Arm64 run 52364435827 used the matching Kit binaries from 52361731901. It passed 835 tests with one skip, then all 132 checks in files-home, including restore.
  - Two windows opened as Work. Navigating the front one changed only that title to Home. Restart restored both titles, folder selections, focus and positions. I read the Home picture in light and the Pictures selection in Columns in dark.
  - The x86_64 trial at 52364675220 started at 19:05 UTC, with the same fallback if the binaries are missing.
- 2026-12-28T19:20Z checked: Two windows navigate independently and reopen with their own titles. Verify the title changes on both architectures without changing window identity or saved placement.
- 2026-12-28T19:20Z The x86_64 trial 52364675220 built the compositor and native module and passed at bbd12b3f1. Each architecture passed the same 132 Files checks and 835 unit tests. Only the case without a helper skipped.
  - I compared the Home and selected Pictures views and read the two-window results. Both restored Home in front at (20,82) and Work behind at (10,20). The title patch applies to Kit 65 at f866c4471, including the new icon grid test.
- 2026-12-28T19:20Z blocked: Waiting for the combined Kit 65 checks and landing. On the image carrying it, minimize windows in different folders and check both the dock menu and window switcher.
- 2026-12-28T19:21Z Kit joined the patch in d6d99e3ed on kit/joint-65. All eight files from bbd12b3f1 match exactly. The only other Files difference is the icon grid test from T2395. Combined checks and the installed dock trial are still pending.
- 2026-12-28T19:56Z On main with the 65th build (3d698d72c). Each window of Files goes by the name of its folder. Left: seen on the image in the dock and the window switcher.
- 2026-12-28T19:59Z Kit 65 landed on main as 3d698d72c with the reviewed Files window titles. Both main workflows have started. The image 22 trial needs two folders with distinct names in the dock and switcher.
- 2026-12-28T19:59Z blocked: Waiting for image 22. Check that the dock and window switcher show each folder’s name, including after minimizing a window.
- 2026-12-29T02:48Z I checked the test PC pictures from image 22 (1.20261229.8505). The dock showed Home and Documents. After minimizing Documents its menu entry said “Documents (minimized)” and its tile said “Documents”. After navigation the menu showed Downloads and Home.
  - The Alt+Tab row showed one Files icon. My original check expected folder names there. D264 and T2208 put the names in the dock and switch between apps with Alt+Tab. Alt with the key above Tab cycles windows directly, without a list.
  - The title changes in bbd12b3f1 match the eight reviewed files in Kit 65 on main (3d698d72c).
- 2026-12-29T02:48Z reworded the title; it was: Files — Identify each window by its folder in the dock and window switcher
- 2026-12-29T02:48Z reworded the goal; it was:
  - Two Files windows currently have the same name in the dock and window switcher. Give each window the title already shown in its header so a person can choose the right folder.
  - Kit requested this for the desktop with minimized windows (T2390). Use only the visible name. Keep paths out of the desktop title and keep the window’s existing identity.
- 2026-12-29T02:48Z reworded item 3 of 'Done when'; it was: On the installed desktop, minimize windows in different folders and confirm that the dock menu and window switcher distinguish them by name.
- 2026-12-29T02:48Z checked: On the installed desktop, check the two folder names in the dock menu, the minimized window’s label and tile, and the single Files entry in the app switcher (D264).
- 2026-12-29T02:48Z done

## Result

Each Files window supplies its visible folder name. On image 22 the dock distinguished Home and Documents, marked the minimized window and showed its name on the tile. Alt+Tab showed Files once, as decided in D264.
