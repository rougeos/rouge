---
id: T1929
title: Files — Check a folder sort change with two open windows
status: done
owner: Files navigation agent
area: apps
created: 2026-12-27
updated: 2026-12-27T03:05Z
parent: T637
---

## Goal

Use a private replay of the Files navigation and window state on main to test reading a folder’s sort order on entry. Compare active windows, fresh visits, a restart and replacement under an old path. Treat the Downloads preset as changeable and keep view mode independent.

Identify which existing folder identity survives a rename and which cases still require a decision. Use generated folders only. No product or design changes.

## Done when

- [x] Show one window changing its sort while a second stays put, a third opens, and the second leaves and returns. Compare Reset in Downloads with an ordinary folder.
- [x] Report rename, path reuse and restore evidence and what would require new storage or Kit support. Keep any trial private.

## Log

- 2026-12-27T02:57Z started: Comparing current Files state with a private trial that reads the folder sort on entry. Keeping the Downloads reset separate from the view inherited by a new window.
- 2026-12-27T02:59Z Files on main saves a window’s direction and orders rows by name. Changing folders keeps that direction. A fresh window starts ascending.
  - The replay will compare this with reading a private sort record on entry and check view inheritance separately.
- 2026-12-27T03:00Z Replayed FilesWindows, useNavigation and folderRows from 8d7aeeca6 against a generated SQLite database. After one window switched to Z–A, the next window opened at A–Z. The first kept Z–A in another folder.
  - Kit identifyEntries on repeated opens of a generated directory returned the same identity without a selection.
- 2026-12-27T03:01Z Private replay passed. Resetting the account’s simulated Downloads in A left B newest first with its highlight and no notification. C opened alphabetically and inherited A’s icons and width. B kept Columns through refresh and focus, then read A–Z on Back.
  - Search cleared the highlight as designed. After selecting again, Back kept that highlight. Ordinary Reset removed its override. Downloads kept an explicit reset through close and SQLite reopen.
- 2026-12-27T03:01Z checked: Show one window changing its sort while a second stays put, a third opens, and the second leaves and returns. Compare Reset in Downloads with an ordinary folder.
- 2026-12-27T03:02Z Kit’s opaque directory identity matched the pinned handle after a rename and remained equal in a second Node process. A folder created at the old path had its own identity. The saved window still named the old path.
  - In the model the restored window at that reused path got A–Z, the renamed folder kept Z–A, and unchanged windows retained their own orders. A fresh visit used the latest order. An explicitly closed window stayed closed.
- 2026-12-27T03:03Z Replay and limits are in build/t1929/README.md. Run bash build/t1929/replay. Both sequential Node processes passed under the Apps lock.
  - Use the existing parent identity on supported volumes. Store column and direction per folder and preserve an explicit Downloads reset. Restore the window’s own order only for the same proven directory.
  - The trial used generated dates and a simulated Downloads mapping. Complete date ordering, unprovable identities and changed mappings need separate handling. No product edits.
- 2026-12-27T03:03Z checked: Report rename, path reuse and restore evidence and what would require new storage or Kit support. Keep any trial private.
- 2026-12-27T03:05Z I repeated both processes under the Apps lock. Reset in the mapped Downloads folder left the other window alone until Back. The renamed folder kept its setting after restart and the new folder under its old path opened A–Z.
- 2026-12-27T03:05Z done

## Result

The private replay distinguishes a window’s current order from the preference a fresh visit reads. The current Kit identity distinguished a rename from path reuse on this disk.
The production sort still needs storage and complete dates. The trial modeled dates and the Downloads mapping.
