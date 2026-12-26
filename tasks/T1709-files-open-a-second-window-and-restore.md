---
id: T1709
title: Files — Open a second window and restore both in the same process
status: queued
owner: apps-coordinator
area: apps
created: 2026-12-26
updated: 2026-12-26T15:35Z
parent: T1490
---

## Goal

T1706 found that the running Files launcher can show one browser. The window database can already give two browsers independent rows. Kit T820 provides multiple windows in one process. Connect them to an explicit New Window command.

Keep ordinary activation and folder Open distinct from New Window. T1684 covers the first known window in the desktop’s restore offer. Extend that path after Kit’s T1509 integration. Keep the one folder cache, transfer queue and database alive until the session ends.

## Done when

- [ ] Review the New Window command with the owner. Check that a new browser has a new identity, follows the last used view per T786 once available and can navigate without changing its neighbor. Keep commands with the focused window.
- [ ] Check both close orders, closing during a read, activation and an outside Open. Only the first new window reuses the last place. Confirm that a closed controller cannot touch a replacement, and closing one browser leaves transfers and the other browser alive.
- [ ] On restart, restore each known offered window once with its own folder, selection, size and position. Keep an unknown, missing or repeated ID from displacing another. Verify through the installed launcher on the desktop.

## Log

- 2026-12-26T15:28Z Confirmed the active session has one browser and no New Window command. T820 supports several windows per app. Keep T1684 with Kit’s T1509 integration and review the additional browser against that handoff.
- 2026-12-26T15:35Z Kit T1713 tracks how to tell which window presented a change. The ordinary commit notification can be supplied by the other browser. Keep this distinct from opening a second browser.
