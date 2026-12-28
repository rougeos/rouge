---
id: T637
title: Files — Where should folder view settings live?
status: done
owner: apps coordinator
area: apps
created: 2026-12-23
updated: 2026-12-27T03:00Z
parent: T117
---

## Goal

Choose how Files remembers the view people set for a folder when they revisit it.

Today the window database saves the current folder, selection and sort direction for restoration. A separate folder preference would apply across windows.

## Choice

I like your idea for sort order. Use Name A–Z as the fixed default. Give Downloads a visible Date Modified, newest first override. A sort change would apply to that folder across windows. Reset to Default would return it to Name A–Z.

List, Large Icons and Columns would stay with the window, as you chose in T786. They would never change when you enter Downloads.

Is that the distinction you want?

1. Yes. Save only the sort override per folder, including a changeable Downloads preset.
2. Keep both sort and view with the window. No Downloads preset.

Lean: 1

## Answer

- 2026-12-27T02:53Z option 1: Yes. Save only the sort override per folder, including a changeable Downloads preset.; We might still need something to be per-window here. When I change a sort order, I'm not sure I want it to magically update in other windows that are currently showing the same folder. So maybe windows only read the sort order on folder open?

## Done when

- [x] Record the owner’s preference for folder views and keep it distinct from restoring a window.
- [x] Identify the behavior to verify on reopening and renaming a folder.

## Log

- 2026-12-23T06:11Z started
- 2026-12-23T06:11Z asked: If you sort one folder differently and visit it in a new window, should Files remember that choice? I recommend a per-folder record in the Files SQLite database. It keeps your folders clean and works in read-only locations. Selection and navigation would stay specific to each window. Folder metadata could travel with the folder on some filesystems, but would modify it. Window-only settings would follow the window from folder to folder. (1: Remember each folder in the private Files database; 2: Keep metadata on each folder where supported; 3: Use one default and keep changes local to the window)
- 2026-12-23T07:17Z answered: option 3 (Use one default and keep changes local to the window); I'm wondering how we should approach this. I don't like the macOS way today. Maybe when you change the order it affects only the current folder in the current window, but then there's a save button next to it or something that makes it the default? Look at how other file explorers do this across various OSes and give me options.
- 2026-12-23T07:17Z The owner, 2026-12-23 UTC
  - “Use one default and keep changes local to the window”
  - “Maybe when you change the order it affects only the current folder in the current window, but then there’s a save button next to it or something that makes it the default? Look at how other file explorers do this across various OSes and give me options.”
  - Comparing how sort changes, explicit defaults, and revisiting a folder work across systems. The exact behavior remains open. No storage changes yet.
- 2026-12-23T07:20Z Comparison for the owner, using the product manuals and current GNOME source.
  - Finder remembers a folder’s sort, with a separate default by view. GNOME Files also remembers sort key and direction for ordinary folders. This makes exploratory changes stick.
  - Windows File Explorer uses folder-type templates. Dolphin can share a view, remember it per folder, or explicitly apply a default. Directory Opus lets people save a format for one folder or as the default.
  - Our proposal makes the action narrower. Only the sort column and direction change. Other windows, the selection and whether folders come first stay intact. The references are in the Files spec under Folder sort options.
- 2026-12-23T07:20Z asked: You sort Downloads by newest first to find a file. What should Files remember? I recommend one default. A click changes only Downloads in this window. Visit Documents and it uses the default. Return to Downloads in this window and it is still newest first. A new window starts from the default. Restoring your window after a restart keeps your work. When the order differs, the Sort menu beside the column offers “Use as Default for All Folders” and “Reset to Default”. Changing the default affects future visits without moving rows in other open windows. Finder and GNOME Files remember ordinary folder sorts automatically. Windows uses folder types. Dolphin and Directory Opus offer explicit ways to save a broader view. I would keep the explicit action and save just the sort. (1: One default. Remember changes per folder in this window until it closes.; 2: Same, plus “Remember for This Folder” across windows when I ask.; 3: Remember only the current visit. Back restores it, a fresh visit resets it.; 4: Use one sort throughout this window, including when I change folders.)
- 2026-12-23T07:21Z The original answer is preserved on main at 6283a4209. The follow-up compares per-window, explicit folder, per-visit and window-wide behavior. Check two windows, Back, a fresh visit, relaunch, an explicit close, a rename and a new folder reusing the old name.
- 2026-12-23T07:21Z checked: Identify the behavior to verify on reopening and renaming a folder.
- 2026-12-23T11:55Z The owner requested large icons, list and columns on 2026-12-23 (T775). Icon positions follow the grid. The request does not settle how broadly a view preference should be remembered. The current question covers sorting.
- 2026-12-26T07:50Z answered: The problem is that why a global default make sense, there are a few folders like Downloads where we want the order to be different out of the box. Maybe we could start with a non-changeable global default (alphabetical), and per-folders overrides (made clear in the UI), and for Downloads we have an out of the box override (that can be changed, like any other folder). What do you think?
- 2026-12-26T12:01Z I recommend separating sort order from view mode. Files can show Downloads newest first and keep List, Columns or Large Icons unchanged as you navigate. T786 settles one view per window, inherited by a new window.
- 2026-12-26T12:01Z asked: I like your idea for sort order. Use Name A–Z as the fixed default. Give Downloads a visible Date Modified, newest first override. A sort change would apply to that folder across windows. Reset to Default would return it to Name A–Z. List, Large Icons and Columns would stay with the window, as you chose in T786. They would never change when you enter Downloads. Is that the distinction you want? (1: Yes. Save only the sort override per folder, including a changeable Downloads preset.; 2: Keep both sort and view with the window. No Downloads preset.)
- 2026-12-27T02:53Z answered: option 1 (Yes. Save only the sort override per folder, including a changeable Downloads preset.); We might still need something to be per-window here. When I change a sort order, I'm not sure I want it to magically update in other windows that are currently showing the same folder. So maybe windows only read the sort order on folder open?
- 2026-12-27T02:56Z The owner chose the visible Downloads preset and suggested reading the saved order when opening a folder. I will check that other open windows keep their existing order while new visits see the saved choice.
- 2026-12-27T02:59Z D546 records a fixed Name A–Z default and a visible Downloads override that can be changed or reset. Sorting changes the current window and future opens. A second window already there keeps its order. D530 still keeps the view with the window.
  - T1929 checks the read on entry, history, restart, rename and reuse of a folder name.
- 2026-12-27T03:00Z checked: Record the owner’s preference for folder views and keep it distinct from restoring a window.
- 2026-12-27T03:00Z done

## Result

D546 and the Files specification landed in 688064ef2. The saved folder order applies to future opens. Other open windows keep their current order. The implementation trial continues in T1929.
