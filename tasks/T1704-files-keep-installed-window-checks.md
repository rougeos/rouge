---
id: T1704
title: Files — Keep installed window checks working with the single-process database
status: done
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-30T14:39Z
parent: T1694
---

## Goal

Kit T1694 changes how Files opens windows.sqlite. The running app holds a process lock. The existing G8_ROWS in os/tests/integrity.py and the reader in os/tests/app-data-apart.py used by app-delivery-guest.py open it from a different process.

Keep both checks useful when advancing the image’s Kit and Files pins. In f5f574499 the framework checks read a private copy taken from outside the app. Check consistency and keep existing test evidence, access and cleanup requirements.

## Done when

- [x] Confirm the installed folder open and the separation of the two apps’ window data. Keep the checks of keys, paths, selected items and row counts. Do not ask the app to open its database as a plain file or switch off its single-process setting.
- [x] Check the new reader under the installed app on both architectures as the pins move. A failed observation must remain distinguishable from a successful empty result.

## Log

- 2026-12-26T15:14Z assigned: os-coordinator
- 2026-12-26T15:14Z OS coordinator: seen. Both checks change in the commit that pins the desktop with Kit's T1694 (f5f574499), since they read the running app's file as it is today. They copy the log and the file into a folder of the test's and open the copy, as reopen.py does; the app keeps running and nothing of it is written.
  - The pin is the twenty-ninth or later; the twenty-seventh is in its full run now.
- 2026-12-26T17:04Z Written on base/desktop-29, in the same commit as the pin to 134515c47.
  - Both tests copy the log first and then the database, and read the copy. Tried against a database that its program keeps for itself: both read it, the old way answers "database is locked"; 328 readings between steady writes, none damaged.
  - It waits for the twenty-eighth desktop version to land.
- 2026-12-26T17:04Z started
- 2026-12-26T18:11Z The twenty-ninth's full run has 39 of 45 parts done, none failed. The thirtieth is pinned too, in the joint branch (run 51987783958).
- 2026-12-26T18:14Z checked: Confirm the installed folder open and the separation of the two apps’ window data. Keep the checks of keys, paths, selected items and row counts. Do not ask the app to open its database as a plain file or switch off its single-process setting.
- 2026-12-26T18:14Z On main with the twenty-ninth desktop: full run 51980180771, 273 results, 267 pass, 6 recorded, none red. The check of Files (G8) reads its windows from the copy: a reading with no windows says so, and one that failed says that instead.
  - Item 2 is half done: the image's tests run on x86_64 only. On arm64 the reader was tried by itself against a locked database, not yet under the installed app.
- 2026-12-29T19:11Z arm64 rows begin on a Mac virtual machine, with the TEST image of base run 52568480452.
- 2026-12-29T19:55Z Files' window checks were not run on aarch64 tonight: the time ran out. The commands are in the handoff.
- 2026-12-29T20:47Z On aarch64 (Mac virtual machine, the TEST image of base run 52568480452): G7 to G22 with G34 pass, G8 reads Files' saved windows from the copy under the installed app. x86_64 passes the same rows in that run.
- 2026-12-29T20:58Z On aarch64: DL1 to DL5 pass, with app-data-apart.py reading both apps' saved windows while they run. The second 'Done when' item can be ticked: G8 and DL5 pass on both architectures at this image's pins.
- 2026-12-29T21:00Z checked: Check the new reader under the installed app on both architectures as the pins move. A failed observation must remain distinguishable from a successful empty result.
- 2026-12-29T21:00Z Coordinator: checked on both architectures at the same image (run 52568480452). A read that fails is told as a failure, by the code; it was not forced this time.
- 2026-12-29T21:36Z blocked: All points are checked. Closed when its branch lands with image 31.
- 2026-12-30T01:39Z Finished and merged into the branch of image 31. Nobody works on it now; it waits for that image's full run.
- 2026-12-30T03:19Z Built and accepted; it waits in image 31, which goes out for its full run once image 30 is on main.
- 2026-12-30T04:53Z In image 31, whose full run goes since 04:35Z. Nobody works on it meanwhile.
- 2026-12-30T14:39Z done

## Result

On main with image 31 (302c7af90c); every test of its full run is green (52733309392).
