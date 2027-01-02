---
id: T3065
title: Files: all of the sidebar's places are read ahead, every time
status: done
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-02T04:04Z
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
- 2027-01-01T23:56Z Image 43, x86_64 VM: right. All three places showed every file and thumbnail in 7 rounds, also after close, Quit and coming back (gh-53209473148).
- 2027-01-02T03:29Z On the build of 53219419430, x86_64 VM (gh-53240517370): each sidebar place lists its files at the first visit, 21 of 21 visits (first start, new windows, after Quit, back again).
- 2027-01-02T04:04Z done

## Result

Each place in the sidebar lists its files at the first visit: 21 of 21. Seen on the build of image 45, which is on main (x86_64 virtual machine): gh-53240517370.
