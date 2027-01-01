---
id: T3033
title: Files: its windows come back after Quit
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T11:11Z
parent: T2769
---

## Goal

On image 39 the windows of Files come back after sign-out, but not after Quit. Files opens with one window at Home.

They should come back with their folders, sizes and places. A window that the person closed before stays closed. This is what Files’ README says already (“Quitting or ending the session keeps the saved rows for open browsers”).

Files needs a word from Kit for it (T3032): today a Quit looks like a close of each window.

## Done when

- [ ] After Quit, by every way to quit, the next opening brings back all windows that were open, and none that was closed before
- [ ] Files opened by Open Folder or a document after Quit: what comes back beside it is decided and checked
- [ ] Seen on an installed image, on both processors

## Log

- 2027-01-01T10:49Z started: Kit has said the form (T3032): onClose gets a reason, closed or quit. Files' half is written against it, for desktop 91. Notes and Terminal with two windows are looked at too.
- 2027-01-01T10:50Z t3033-quit: reading done on kit/t3033-quit (from desktop 90). Kit's branch kit/t3032-quit-reason is not pushed yet, so the tests give the reason through the test's stand-in window.
- 2027-01-01T10:58Z t3033-quit: Files half is pushed on kit/t3033-quit with Kit's T3032 merged. Files suite passes on the Mac; 12 new launch tests failed before the change. Cause confirmed by test: Quit closed each window by onClose and Files deleted its row. Next: window check on both processors.
- 2027-01-01T11:00Z t3033-quit: window check with a real Quit (Command-Q and the desktop's close) is in back.py; hosted jobs 53128844422 (arm64) and 53128853853 (x86_64) are running part files-home at 26d9ba1bcf. Notes and Terminal have one window each and no way to open a second, and their data is in their databases: nothing to change there.
- 2027-01-01T11:11Z t3033-quit: first real-Quit window check (arm64, 53128844422): both windows come back with folder and place, but the back one is on top. Fixing the order. x86_64 (53128853853) stopped earlier, at a Trash test of homeTrash.test.mjs.
