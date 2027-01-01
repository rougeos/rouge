---
id: T3065
title: Files: all of the sidebar's places are read ahead, every time
status: queued
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T19:14Z
---

## Goal

Files reads the folders of its sidebar ahead, so that the first visit shows at once. Now and then it reads only Documents, and Downloads and Projects never come.

Seen by Kit, 2027-01-01, in a test on the Mac, 5 times of 40 on main: standardFolders.test.mjs, “a fresh account supplies all three exact destinations after the initial unknown state”. All three places are in the sidebar; only the reading ahead is not complete. Not seen on Linux.

## Done when

- [x] The cause is known, and the test passes 200 times of 200 on the Mac and on Linux, without a longer wait in it
- [x] If a person can meet it, a test shows that case too

## Log

- 2027-01-01T14:02Z Apps: cause found, on kit/t3065-read-ahead at ad603858cc.
  - The read-ahead stopped when the Files folder was being read again (a normal recheck, or something arriving in it) and counted the round as done. The cache itself was right.
  - Now a round ends only when it reaches the last place. Two new tests fail every time without the repair. Types and the Mac suite pass. Repeats and Linux runs are going.
- 2027-01-01T14:25Z Apps: ready on kit/t3065-read-ahead at 2fe8ca7f8e, for desktop 93.
  - The folder tests pass 200 of 200 on the Mac and on Linux, both processors (53150966680, 53150973149). Files' whole suite on Linux: 1065 pass, 1 skipped, on each.
  - A person can meet it: if the Files folder changes during the first read-ahead, the later places are read only when opened. Nothing is lost.
- 2027-01-01T14:25Z checked: The cause is known, and the test passes 200 times of 200 on the Mac and on Linux, without a longer wait in it
- 2027-01-01T14:25Z checked: If a person can meet it, a test shows that case too
- 2027-01-01T14:25Z Read and accepted by the coordinator for desktop 93: kit/t3065-read-ahead, 2fe8ca7f8e.
- 2027-01-01T19:14Z On main with desktop 93 (7ee7867797), which comes with image 43. To be seen there.
- 2027-01-01T19:14Z On main with desktop 93 (7ee7867797). It is looked at once on image 43, then closed
