---
id: T1865
title: Files — Keep a recovery copy on the original opened source
status: done
owner: t1865-copy-open-file
area: kit
created: 2026-12-27
updated: 2026-12-27T03:45Z
parent: T1155
---

## Goal

D535 lets an authorized recovery copy finish using the original open file when an app is removed or reinstalled. A request that has not opened that file needs current authorization. The app ID and the identities of the file and its folder can stay the same through a reinstall that keeps data.

In T1862 a worker waiting to open and a worker holding the checked file both showed zero bytes before progress. Canceling both stopped the authorized copy. Continuing both allowed a new lookup after a reinstall. A shared copy may have no progress report at all.

Identify how Files and Kit can tie admission to the checked file, in coordination with OS T770 and Kit T1331. The current copy accepts a directory and a name, so a prior open alone still permits a second lookup.

## Done when

- [x] Show how the original open source can finish without reopening a name while a later attempt needs fresh confirmation. Explain the ordering between a change to the installation and an outstanding source open. Coordinate any missing service guarantee with OS.
- [x] Check both event orders with unchanged file identities, a shared copy without progress, a collision and a late cancellation. The destination must remain exclusive. Keep user Stop independent from retirement of unopened requests and tell Apps how to use the result.

## Log

- 2026-12-27T00:20Z reworded the goal; it was:
  - D535 lets an authorized recovery copy finish using the original open file when an app is removed or reinstalled. A request that has not opened that file needs current authorization. The same installation ID on screen, filename and folder identities can outlast removal with data kept.
  - In T1862 a worker waiting to open and a worker holding the checked file both showed zero bytes before progress. Canceling both stopped the authorized copy. Continuing both allowed a new lookup after a reinstall. A shared copy may have no progress report at all.
  - Identify how Files and Kit can tie admission to the checked file, in coordination with OS T770 and Kit T1331. The current copy accepts a directory and a name, so a prior open alone still permits a second lookup.
- 2026-12-27T00:32Z Kit's proposal, sent to Apps and OS. It is read from the code, nothing is tried yet.
  - The order is: open, then ask, then copy what is open.
  - 1) Files opens the source itself with openRegularFile, in the folder it already has open.
  - 2) After that it asks the service, freshly, for the installation's identifier. Only the one that the person confirmed counts. No answer, or another one, closes the file and asks the person again.
  - 3) The copy is given the open file and not a name. No name is looked up again, so what comes later can neither move it to another installation nor stop it.
  - Why this needs no ordering of events: an identifier is never used twice. If the confirmed one is still in force after the file is open, no other installation existed when it was opened.
  - What is missing in Kit: copyWithoutReplacing takes a folder and a name today. It gets a second form of source, an open file. The destination's rules stay as they are.
  - What it needs from the service (T770): a removal ends the identifier before anything in the app's folder changes, and a new installation has its new one before its program can write there. A reading that began before the change must not be answered with the old one after it.
  - Stop by the person stays the copy's own signal. What has no file open yet is retired by step 2 alone, without a cancel.
- 2026-12-27T00:33Z Agreed with the base's side and with Apps (read in the service's code by the base's coordinator).
  - The order is open, start a fresh call, compare. The call has to BEGIN after the file is open; an answer whose call began earlier, or a watch's word, is never used. A late answer does no harm: if it names the confirmed installation, that one was there without a break, and the open lies in between.
  - The service keeps its half today: a removal does not touch the app's folder, and an installation's identifier is the folder its program was unpacked into, so nothing can start before it is there. T770 deletes the data after the program, with a test for it.
  - Two cases to keep in mind. An app of the image has no identifier: there the app's own folder is compared by the open descriptor. After a removal that keeps the data the service names no installation, so the person is asked again.
  - Kit's piece: copyWithoutReplacing takes an open file as its source. It duplicates the file before it returns its promise, compares the item on the open file itself, never falls back to a name, and keeps the destination exclusive. Once the copy has begun only the person's Stop ends it, and a copy that has its name already stays.
- 2026-12-27T00:35Z Two more conditions from Apps. The state counts beside the identifier: a yes given while the app was installed cannot start a copy once only its data is left, even if every identifier is the same; a new yes there may (D525).
  - For an app of the image, the folder that was opened does not show a reset by itself. It is compared with the folder that has the name now, while the old one is still open. A reading that is not to be had leaves the request unproven.
- 2026-12-27T01:10Z assigned: t1865-copy-open-file
- 2026-12-27T01:10Z Handed out: the copy takes a file that is already open as its source, reads it by position, and never looks up a name for it. T1858 follows in the same hands.
- 2026-12-27T01:11Z started
- 2026-12-27T01:11Z Plan: read the open source by position (the copy moves no shared reading position), refuse pipes, folders and write-only descriptors up front, a removed name is left to the ordinary copy where sharing refuses it; tests in the core and in the package, then hosted jobs and a kit run.
- 2026-12-27T01:14Z Code, tests and page pushed on kit/t1865-copy-open (ceb98d1c3). Hosted job gh-52036567894 runs the clean checks and then the faults.
- 2026-12-27T01:28Z Hosted: gh-52036567894 clean tests green (copy 25, interface 8, fs package 78 of 78, typecheck), gh-52037600896 clippy green. Faults seen red: shared position, lookup by name, no access check, no type check, item not compared, taken name, duplicate taken late, cancel lost. A kit run with x86_64 and macOS is going; T1858 begins meanwhile.
- 2026-12-27T02:18Z Kit run 52038112826 on ceb98d1c3 passed, x86_64, macOS 15 and macOS 27 included.
  - A removed source is taken by both ways of sharing: FICLONE on btrfs, fclonefileat on APFS. ext4 copies it.
  - fs volumes: 122 of 122 core checks on btrfs and on ext4; macOS package tests 67 passed, 0 failed, 11 skipped.
  - Ready for the coordinator to read.
- 2026-12-27T03:45Z checked: Show how the original open source can finish without reopening a name while a later attempt needs fresh confirmation. Explain the ordering between a change to the installation and an outstanding source open. Coordinate any missing service guarantee with OS.
- 2026-12-27T03:45Z checked: Check both event orders with unchanged file identities, a shared copy without progress, a collision and a late cancellation. The destination must remain exclusive. Keep user Stop independent from retirement of unopened requests and tell Apps how to use the result.
- 2026-12-27T03:45Z done

## Result

On main in ac14b9de7 (the thirty-sixth). A copy takes a file that is already open as its source: it reads that very file, never looks its name up again, and keeps the destination exclusive.

- The order, agreed with Apps: open the source, then make a fresh call that begins after the file is open, compare, and copy what is open.
- The person's Stop ends a copy; retiring a request that has not opened its source is separate.
- Checked on arm64, x86_64, macOS 15 and macOS 27 (run 52038112826), with eight faults put in and caught.
- Not tried: a source on a network share or a FUSE file system.
