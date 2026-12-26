---
id: T1704
title: Files — Keep installed window checks working with the single-process database
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-26T17:04Z
parent: T1694
---

## Goal

Kit T1694 changes how Files opens windows.sqlite. The running app holds a process lock. The existing G8_ROWS in os/tests/integrity.py and the reader in os/tests/app-data-apart.py used by app-delivery-guest.py open it from a different process.

Keep both checks useful when advancing the image’s Kit and Files pins. In f5f574499 the framework checks read a private copy taken from outside the app. Check consistency and keep existing test evidence, access and cleanup requirements.

## Done when

- [ ] Confirm the installed folder open and the separation of the two apps’ window data. Keep the checks of keys, paths, selected items and row counts. Do not ask the app to open its database as a plain file or switch off its single-process setting.
- [ ] Check the new reader under the installed app on both architectures as the pins move. A failed observation must remain distinguishable from a successful empty result.

## Log

- 2026-12-26T15:14Z assigned: os-coordinator
- 2026-12-26T15:14Z OS coordinator: seen. Both checks change in the commit that pins the desktop with Kit's T1694 (f5f574499), since they read the running app's file as it is today. They copy the log and the file into a folder of the test's and open the copy, as reopen.py does; the app keeps running and nothing of it is written.
  - The pin is the twenty-ninth or later; the twenty-seventh is in its full run now.
- 2026-12-26T17:04Z Written on base/desktop-29, in the same commit as the pin to 134515c47.
  - Both tests copy the log first and then the database, and read the copy. Tried against a database that its program keeps for itself: both read it, the old way answers "database is locked"; 328 readings between steady writes, none damaged.
  - It waits for the twenty-eighth desktop version to land.
- 2026-12-26T17:04Z started
