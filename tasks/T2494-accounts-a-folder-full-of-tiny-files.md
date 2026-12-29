---
id: T2494
title: Accounts: a folder full of tiny files refuses saves while it still shows free space
status: done
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-29T23:17Z
parent: T2479
---

## Goal

A person whose folder holds very many tiny files is told the truth about the room that is left.

Seen in a trial on our image on 2026-12-28: tiny files filled the file system's own bookkeeping while about 580 MB still read as free. Every save was then refused for 39 to 57 seconds. No old file was lost.

Settings and the warning go by the free space alone, so the person is told that there is room.

Giving the folder more room at 90 % of the bookkeeping put the refusals off by about 20 seconds and did not stop them.

## Done when

- [x] What a person is told about the room left counts the file system's own bookkeeping too; seen red without the change
- [x] It is known how often this happens with ordinary use (a mail folder, a developer's folder), with figures

## Log

- 2026-12-29T11:00Z started
- 2026-12-29T11:00Z Reproduced on a loop image: with the folder's bookkeeping full, hundreds of MB read as free while no new file can be made. Any program can read the numbers that show it.
- 2026-12-29T12:10Z What a person is told now counts it: such a folder reads 0 free; other folders read as before. A test on a real file system fails without the change. Committed on a work branch, not pushed.
- 2026-12-29T12:10Z Ordinary use, 200,000 files each: small mail takes about 1.4 KB of bookkeeping a message, larger mail and developer files about 1.1 KB. It runs out only where big files took all the room first and were then partly deleted.
- 2026-12-29T12:10Z checked: It is known how often this happens with ordinary use (a mail folder, a developer's folder), with figures
- 2026-12-29T12:11Z Read, and right. Settings and the warning now say that nothing is free when a folder can take no new file. It goes with the image after 27.
  - Next, by the same agent: such a folder is given more room before it comes to that, where the disk has any.
- 2026-12-29T12:18Z Next piece: the space manager gives a folder that is short of bookkeeping room more, through the growth that exists. Unit tests pass; the tests on real file systems run on a hosted runner.
- 2026-12-29T13:13Z A folder short of bookkeeping room is now given more before it runs out: new files go on past where they were refused, and with a full disk nothing moves. The test on real file systems passes with the change and fails without it. On a work branch, not on main.
- 2026-12-29T13:14Z The second piece is written and read. A folder that nears the end of its room for small files now grows before it is full, as long as the disk has room. On a real file system it then took 10,000 more files where it had refused before. It goes with image 28.
  - One case is still silent: two people signed in, the disk given out whole, and nobody over their share. An agent repairs that now.
- 2026-12-29T14:16Z started
- 2026-12-29T14:16Z A folder that can take no new file now gets room from the other folders where the disk has none, and where none can be had its own figures say that nothing is left. Unit tests seen red without it; real file system tests running.
- 2026-12-29T14:53Z Main's run of image 25 showed a related case, on the outer disk and not in the folder: a task of its own now.
- 2026-12-29T16:14Z On a work branch: with the disk given out whole, the other folders give a folder of small files its room; where none can be had, the warning comes. The test on real file systems passes with the change and fails without it.
- 2026-12-29T16:17Z The last silent case is closed. Where the disk is all given out, the other folders give a folder of small files its room, those with the most free first; none gives what it needs itself.
  - Where no room can be had, the person is now warned: the figures say that nothing is free, and Settings counts the unused rest as kept.
  - All 530 unit tests pass. The test on a real file system is red without the change and green with it. In image 29.
- 2026-12-29T17:25Z In image 29. Its first build is ending; the full run comes right after.
- 2026-12-29T19:05Z In image 29, whose full run began at 18:34Z; it goes on with that run's result.
- 2026-12-29T21:36Z blocked: Built and read; in image 29, whose full run is going. Closed or tried further once it is on main.
- 2026-12-29T23:17Z checked: What a person is told about the room left counts the file system's own bookkeeping too; seen red without the change
- 2026-12-29T23:17Z done

## Result

On main with image 29. A folder full of tiny files gets room from the others where the disk is all given out; where none can be had, the person is told that nothing is left.
