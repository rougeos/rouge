---
id: T2063
title: Live queries: window state is saved even when the disk is full
status: done
owner: t2063-state-room
area: kit
created: 2026-12-27
updated: 2026-12-28T03:44Z
---

## Goal

An app keeps its windows, open folders and panel sizes in a small database whose room is set aside in advance, so that saving them works when the disk is full.

The owner, 2026-12-27, on T1207, choosing "Reserve space for window state and leave it out of history and backups": "I'm fine to reserve space, and I really don't think we should optimize anything related to backups/history. It's 1MB, who cares."

Two calls in the framework: one that opens this database (`LiveDb.openState(name)` in the trial's page), and one that says whether an error means "the disk is full" (`isDiskFull(error)`). Live queries work on it as on any other.

What the trial of T1632 found, to build on:

- About 1 MB for each app: a log of 0.5 MB that is kept when the app ends, the index in memory, and short reads.
- It has to lie in a folder that is not copied on write and has no history, since a snapshot breaks the reserve. The base makes that folder, and names it on a page of its own first.
- Settings, drafts and transfer records stay where they are, with their history.

Nothing special is built for backups.

## Done when

- [x] With the folder full, and with another program filling it, a running app and one that starts again keep 200 of 200 small writes, on our own kernel, with two connections in the app
- [x] New rows are tried as well as changed ones, up to the size that is set aside, and what an app is told when it is used up
- [x] The log is still there after every way an app ends: closed, killed, ended by the system, a clean end of its last window
- [x] A power cut while the folder is full leaves a database that opens, and it is said how many of the last writes can be missing
- [x] An app asks one question to know that the disk is full, and the change page says when to use it
- [x] An app's very first start with the folder already full gets an answer that it can act on, not a crash or a wait

## Log

- 2026-12-27T12:56Z blocked: The base's page on the folder for this database: its name and who makes it.
- 2026-12-27T13:12Z unblocked
- 2026-12-27T13:12Z blocked: The base's folder for it (T2062), agreed on 2026-12-27 and being built.
- 2026-12-27T13:12Z The folder is agreed with the base (T2062): one for each app, named reserved, with no history and no copying on write, found by the variable ROUGE_RESERVED_DIR in the sandbox and out of it. It is there before the app's first line runs; where it cannot be made, the variable is unset and openState says that no room is set aside.
  - Without checksums a damaged block goes unnoticed there, so the framework checks the database when it opens it, and starts a new one if it is damaged.
- 2026-12-27T13:16Z The base has built the folder (T2062, in its twelfth joint version); os/docs/apps.md there says what it is, under "Room set aside". Two points of the base's for this task:
  - A program that an app opens gets the session's own values back; the framework's list of what to drop there needs ROUGE_RESERVED_DIR too.
  - A folder that came back without its mark, from a restored or copied account, is made anew at the app's start: openState then makes a new database, as for a damaged one.
- 2026-12-27T13:23Z assigned: t2063-state-room
- 2026-12-27T13:23Z unblocked
- 2026-12-27T13:23Z The base has built the folder, so this is not blocked any more: it is written and tried against a folder made the same way, and against the image once the base's twelfth version is out.
- 2026-12-27T13:23Z started
- 2026-12-27T13:24Z Branch kit/t2063-state-room from 494412137.
  - node:sqlite of 26.15 has no way to ask SQLite to keep the log (no file control, no option); it does load extensions.
  - Tried on macOS: with the database's folder read-only, close keeps the log. Plan sent to the coordinator.
- 2026-12-27T13:24Z Plan sent to kit-coordinator through agentcom; waiting for the answer before writing code.
- 2026-12-27T13:39Z openState, isDiskFull, appFolders().reserved and the opener's list are written and pushed (f8399e9ba).
  - The log is kept by SQLite's own switch, set by our native module loaded as an extension into that connection.
  - Hosted job gh-52116905629 builds and tests it; the full-volume trial runs next, in a kit run.
- 2026-12-27T13:44Z gh-52116905629: live-query 68/68, system 288 passed and 1 skipped, dev-folders 7/7, typecheck clean. Clippy is not installed there.
  - kit run 52117580238 started: the whole kit checks, and the full-volume trial clean, then with each of the four faults put back (a temporary commit, taken out before landing).
  - Expected red: no-keep turns close/end/filled-by-another new-start; no-room the running writes and new rows; shared-index and cow the running writes.
- 2026-12-27T14:05Z kit run 52117580238, unit job: npm test passed with state.test running (68/68, none skipped), cargo test and typecheck passed. The trial did not run: node is not on the PATH of the privileged container's plain shell. Fixed locally; reading the behaviour shards before the next push.
- 2026-12-27T14:27Z Full-volume trial on btrfs (hosted arm64, kernel 7.0.0): all five endings, another program filling, first start full and the power cut (1 write of 200 lost) pass; the four faults go red.
  - Two connections: with no wait the second was told 'locked' 200 of 200; openState now waits up to 1 s (coordinator's figure).
  - Found: once the free pages are used, a later page cannot be checkpointed into the file, so the log cannot start over and even same-length rewrites fail (100 of 200). Fix in trial: the database may not grow past its file (max_page_count). gh-52122714990.
- 2026-12-27T14:37Z Trial gh-52122714990: clean 0 failed with the size cap. With the cap removed the checkpoint answers 'full' and 100 of 200 same-length rewrites fail: that was the cause (a new page that cannot go into the file), not a reader or a page split.
  - Apps found openState standing 5.3 s while another process wrote. The opening now waits 50 ms and answers inUse. Tests and their two faults: gh-52123927901.
- 2026-12-27T14:49Z gh-52124691427: state tests 11/11; with the old 5 s wait the four 'in use' checks fail (5,009 ms); with a write added to the opening the second-thread check fails. Trial clean 0 failed, all five faults red.
  - Temporary steps taken out, main merged (a569077c4), the opening's tries now 25 ms. Full kit run 52125448931.
- 2026-12-27T15:16Z Kit run 52125448931 on a569077c4 (arm64): every job that counts passed; x86_64 was still running. In its unit job the full-volume trial: 23 PASS, 0 failed, 47 s; 'in use' told in 60 to 65 ms. Handed to kit-coordinator.
  - Not tried: our own kernel and the image (the base's), x86_64 at hand-in, openState run on macOS.
- 2026-12-27T15:22Z Coordinator: all but accepted, three things first. 1: two threads at the very first start (by reading: kit_room dropped under the other, isNew false with no tables). Writing that check first. 2 and 3: the page, for isNew with two openers and for inUse after a quick restart.
- 2026-12-27T15:40Z The three points are done.
  - First start with two threads: the new check was red first (34 of 50 rounds); then green, 20 runs of 50 rounds, 0 red. A second cause showed: SQLite answers busy without waiting, so the opening is tried again within its 50 ms.
  - The page says who makes the tables, and what an app does on inUse (three lines, stays in the app).
  - gh-52130559091: state tests 12/12, old-wait fault red. gh-52130850565: full-volume trial 0 failed, five faults red.
- 2026-12-27T16:39Z The forty-second version is on main (c8de522f3), this task's work with it, marked "not for use yet" on both pages.
  - Apps found a fault in it (T2130), and the coordinator confirmed it in the code: when the disk is full or the file is damaged, the connection closes first and the files are removed after it. Another start of the app in between loses what it has just made; so does a second connection of the same program.
  - No app calls it, so nothing can be lost today. The repair comes before T2090 begins to use it.
- 2026-12-27T16:41Z A fault found by Apps (T2130): openState removes a database file after closing it, so it can remove one another program or thread has made or opened since. Repair begun on kit/t2063-repair: nothing is removed; a damaged file is emptied in place by SQLite under a lock.
- 2026-12-27T16:50Z Repair pushed to kit/t2063-repair; hosted check and a full kit run (with the full-volume trial) are running. The first check failed on two mistakes in the new tests themselves, now fixed.
- 2026-12-27T17:00Z Repair checked on the hosted runner: the new checks are red on main's openState and with the exclusive locking mode taken out. One further fault found there (two threads starting on a damaged file at the same moment could both be told "inUse") is mended. T2102 merged in at the coordinator's word; hosted checks and a kit run (52141647412) on the merged tree are running.
- 2026-12-27T17:39Z Pushed c520892c2 on kit/t2063-repair: live-query 97 of 97; the first-start check 30 runs without a red. Its one earlier red was the same on main (7 of 500 runs there, 4 of 500 here): a second connection may be told "inUse" on a slow disk and asks again, now said on the page. The full-volume trial on these commits is in the joint run and not read yet.
- 2026-12-27T17:49Z Full-volume trial read on the joint tree (run 52143646931, unit arm64): 0 failed, the new cases included. A damaged file on a full disk is told noRoom and left as it was, then opens new once there is room; a folder where no file can be made is told noRoom.
- 2026-12-27T18:41Z checked: New rows are tried as well as changed ones, up to the size that is set aside, and what an app is told when it is used up
- 2026-12-27T18:41Z checked: The log is still there after every way an app ends: closed, killed, ended by the system, a clean end of its last window
- 2026-12-27T18:41Z checked: A power cut while the folder is full leaves a database that opens, and it is said how many of the last writes can be missing
- 2026-12-27T18:41Z checked: An app asks one question to know that the disk is full, and the change page says when to use it
- 2026-12-27T18:41Z checked: An app's very first start with the folder already full gets an answer that it can act on, not a crash or a wait
- 2026-12-27T18:41Z The repair and T2102's refusal are on main with 993d12960; Files may use openState now.
  - The evidence for the ticked items: the full-volume trial in the unit job on both processor types (31 checks a type, 0 failed): five ways of ending, another program filling the disk, new and changed rows up to the set-aside size, a first start on a full disk, and a power cut, after which the last of 200 writes was missing.
  - Open: item 1 on our own kernel and image, which the base's coordinator can run (node kit/packages/live-query/trial/full-volume.mjs as root).
- 2026-12-27T19:36Z started
- 2026-12-27T19:36Z On main's own run 52154114310 one write of 400 with two connections found the disk full though the room is set aside. Measuring before repairing, on kit/t2063-two-writers.
- 2026-12-27T19:36Z Main's own run of the forty-third (52154114310, unit, arm64): with the disk full and two connections writing without a pause, one write of 400 was told that the disk is full, though the room is set aside. Every other whole run passed.
  - What was stored is sound. An app that writes from one connection has not shown it. Being measured, then repaired.
- 2026-12-27T20:37Z The "full" with two connections: the log outgrew its room because SQLite starts it over only between writes. Repaired on kit/t2063-two-writers-2 (c00f9f42e): a write begins with at most 64 pages in the log, asked under the writer's lock by a second connection. Full-volume trial on the merged head: 100 of 100 rounds with two and three writers on both processor types, 100 of 100 tests.
- 2026-12-27T20:48Z ea30eaedd: a write is made where asking how long the log is, or starting it over, throws, and the wait for others is put back.
  - Live-query 102 of 102 and typecheck on both processor types; each new check seen red with its fault.
- 2026-12-27T20:48Z ea30eaedd read and joined to the forty-fifth's tree. On both types: 102 live-query tests, the two- and three-writer cases and the reading beside them on a really full volume, each new check red with its fault. What is left is the same trial on our own kernel, in the base's image.
- 2026-12-27T21:21Z The repair for two connections is on main with 95865a3af. The whole run 52170767696 was read job by job on both processor types and macOS.
  - Open, item 1: the same trial on our own kernel, in the base's image. Not run: macOS, Bun.
- 2026-12-28T02:39Z blocked: Built and on main. Left is the trial with a full disk on our own kernel, on an image that has it: the base's fifteenth.
- 2026-12-28T03:44Z unblocked
- 2026-12-28T03:44Z checked: With the folder full, and with another program filling it, a running app and one that starts again keep 200 of 200 small writes, on our own kernel, with two connections in the app
- 2026-12-28T03:44Z The full-volume trial ran on a real computer with our own kernel, from the base's fifteenth image: 0 failed, every case.
- 2026-12-28T03:44Z done

## Result

Window state and an app's small writes are kept when the disk is full: room is set aside, an app can ask whether the disk is full, and a power cut leaves a database that opens. Tried on both processor types and on a real computer with our own kernel.
