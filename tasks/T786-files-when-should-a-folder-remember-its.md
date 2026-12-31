---
id: T786
title: Files — When should a folder remember its layout?
status: done
owner: apps coordinator
area: apps
created: 2026-12-23
updated: 2026-12-28T21:00Z
parent: T775
---

## Goal

Decide the scope of the view switch in T775. Reopening a window keeps its working view under D501. T637 covers sort order independently.

## Choice

You switch Pictures to Large Icons, then open Documents. Should Documents also use Large Icons?

I recommend one view per window. Columns stays on while you browse down a folder tree. An explicit “Remember for This Folder” could let Pictures open in Large Icons across windows without changing other folders.

Reopening a window restores the view you left it in. Sorting is a separate choice in T637. Icons always arrange themselves.

1. Use one view throughout this window, with an explicit option to remember a folder across windows.
2. Use one view throughout this window, with no folder preferences.
3. Remember each folder’s view automatically in this window only.
4. Remember each folder’s view automatically across windows.

Lean: 1

## Answer

- 2026-12-26T07:55Z option 2: Use one view throughout this window, with no folder preferences.; I think we can start with no folder pref. And next open window just follows what the last used window used. (Using an architecture similar to [the reference app]'s for windows, backed in a SQlite db, could make this very easy).

## Done when

- [x] Record the answer and check navigation, new windows and restoring two windows with different views.

## Log

- 2026-12-23T12:10Z started
- 2026-12-23T12:10Z asked: You switch Pictures to Large Icons, then open Documents. Should Documents also use Large Icons? I recommend one view per window. Columns stays on while you browse down a folder tree. An explicit “Remember for This Folder” could let Pictures open in Large Icons across windows without changing other folders. Reopening a window restores the view you left it in. Sorting is a separate choice in T637. Icons always arrange themselves. (1: Use one view throughout this window, with an explicit option to remember a folder across windows.; 2: Use one view throughout this window, with no folder preferences.; 3: Remember each folder’s view automatically in this window only.; 4: Remember each folder’s view automatically across windows.)
- 2026-12-26T07:55Z answered: option 2 (Use one view throughout this window, with no folder preferences.); I think we can start with no folder pref. And next open window just follows what the last used window used. (Using an architecture similar to [the reference app]'s for windows, backed in a SQlite db, could make this very easy).
- 2026-12-26T14:19Z D530 records one view per window, inherited from the most recently used window on creation. T775 covers the three views. Check two windows after a restart before closing.
- 2026-12-26T16:40Z As in T161, the private app’s name in the owner’s words appears here as “[the reference app]”.
- 2026-12-26T16:40Z The v7 candidate on 51b1cafe4 kept each saved window’s view and sidebar width through restart. A fresh window inherited the active browser’s choices even after the two windows closed in the opposite order. Checking the combined Linux runs in T1720. The three live views and installed two-window restore remain with T775 and T1709.
- 2026-12-26T16:47Z blocked: The storage candidate is covered by T1720. The live switch between three views needs the T775 review. Installed two-window restoration depends on T1709.
- 2026-12-26T17:35Z T1720 landed on main in 657851192. The database and new-window rules now support D530. T1709, T775 and T875 still cover the visible controls and the two-window comparison.
- 2026-12-27T02:59Z T637 keeps the saved sort with the folder. The open window reads it on entry and keeps its current order if another window changes it. The view and sidebar remain per window.
- 2026-12-28T12:58Z blocked: View storage landed in T1720. Connect the live view picker under T775, then check per-window restoration on the installed desktop with T1709 and T875.
- 2026-12-28T12:58Z Connecting the live toolbar in T775 to the window state from T1720. The installed two-window trial still depends on T1709.
- 2026-12-28T13:03Z The picker now reads and writes the live view subscription for this window. Navigation and sorting have their own state, and entering Rename leaves the saved choice untouched.
- 2026-12-28T13:06Z The live picker test passed against SQLite. A second browser inherited Large Icons while the first stayed independently switchable to Columns.
  - The first browser kept its visit and exact selection. An external view change updated the mounted picker.
- 2026-12-28T13:08Z Reopened a file-backed SQLite database, mounted the two Files windows in reverse order, and confirmed one resumed in Columns and the other in Large Icons.
  - Rename left the stored view unchanged. Switching one picker left the other window alone. This was a Node test. Installed desktop verification remains open.
- 2026-12-28T13:15Z In the local Files integration at 902938700, two windows reopened from the same SQLite file in reverse order and restored their different views. A later choice in one left the other unchanged. The installed desktop check stays open.
- 2026-12-28T13:17Z blocked: Each window now restores its view in local commit 902938700. Check after sign-in on an installed desktop with T775, T1709 and T875.
- 2026-12-28T15:15Z The window picker and database tests are on main at 00733f960. The ten compositor restore checks in 52317358443 passed on both architectures, including two folders, two selections and closing the front window.
  - Those checks use the default view. The installed test still needs two different views, one restored to Columns and the other to Large Icons.
- 2026-12-28T15:15Z blocked: Waiting for the image with T775 to verify two different folder views after sign-in, with T1709 and T875.
- 2026-12-28T21:00Z Reviewed the installed Files windows on image 1.20261228.8253 from main, Kit 64. Ctrl+N opened a second Home window in List. After navigation and a fresh sign-in, Documents returned in Columns and Downloads in Large Icons. Reopening after closing both gave one Home in Large Icons.
  - The two windows kept different views and sidebar widths. The database tests at 642944739 cover opposite focus and close orders. T1706 separately checks window placement.
- 2026-12-28T21:00Z checked: Record the answer and check navigation, new windows and restoring two windows with different views.
- 2026-12-28T21:00Z done

## Result

Files keeps one view per window (D530). A new window follows the most recently used view. The picker and saved state landed on main in 00733f960 and 657851192. The test PC restored Documents in Columns and Downloads in Large Icons after sign-in on image 1.20261228.8253.
