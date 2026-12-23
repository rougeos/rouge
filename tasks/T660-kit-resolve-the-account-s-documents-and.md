---
id: T660
title: Kit — Resolve the account’s Documents and Downloads folders for Files
status: done
owner: t194-overlays
area: kit
created: 2026-12-23
updated: 2026-12-23T11:16Z
parent: T658
---

## Goal

D407 gives new accounts Documents, Downloads and Projects. OS supplies user-dirs.dirs in T493. Files T658 needs the two configured locations for navigation, localized display names and the new Open and Save dialogs (T659).

For example, an account can send Downloads to a folder below Home with a different name. Files needs that exact folder and must not invent another Downloads at the root. A missing setting or a mapping to Home must not duplicate Home in Favorites. A path outside Home must not extend the scope of Files.

Projects has no standard entry in the current design. Files recognizes it separately. The Apps agent found no Kit interface for the other two folders.

## Done when

- [x] Supply Files with the current account’s Documents and Downloads locations. Handle missing configuration, redirected folders including a nested one, and entries that resolve to Home or lie outside it.
- [x] Agree on the interface with Apps before binding it. Verify exact folder identity, fallback on an old account and behavior on a new account with OS T493. Keep the first Files listing independent of a slow read.

## Log

- 2026-12-23T06:55Z assigned: coordinator
- 2026-12-23T07:03Z assigned: t194-overlays
- 2026-12-23T07:04Z started
- 2026-12-23T07:04Z Started, branch kit/t660-folders from main. First the types, sent to the Files agent and the apps coordinator, agreed before the source is built (the coordinator's order).
- 2026-12-23T07:05Z The types sent to the Files agent and the apps coordinator, to agree before the build: one source, folders.standard, its value { documents, downloads }.
  - Each is the folder's path from Home as it is on disk, or undefined for none (no file, no line, missing, Home itself, outside Home); not read yet is the source's own unknown state.
  - Links are followed to the real folder; a name that is not UTF-8 comes as bytes, never as a string that names another folder.
  - Answered the coordinator: read in the app's process with node's fs, no helper; the author's side of D228 is unchanged, its line on one helper per family needs a sentence from the coordinator.
- 2026-12-23T07:05Z The Files agent (T658, T659) agreed to the types as sent: string or bytes, links resolved to real folders strictly inside Home, unknown distinct from none, both paths in one value, updated while observed.
  - Waiting for the apps coordinator's answer before building.
- 2026-12-23T07:07Z The apps coordinator agreed too, for T658 and T659. Building the source now.
- 2026-12-23T07:09Z The source is written: folders.standard in kit/packages/system (src/standardFolders.ts), on kit/t660-folders at ef500617 [skip ci]. Read in the app's process with node's fs, one operation at a time.
  - Each path is followed from the root name by name, links included, and each directory on the way is watched for the one name taken from it, so a folder above renamed or a link turned elsewhere is seen.
  - 18 tests over made-up accounts: the coordinator's seven cases, and hostile things in the file's place (a pipe, a folder, 5 MB), changes, a burst, rest, the end.
  - Queued on the build machine (7 runs ahead); not run yet.
- 2026-12-23T07:34Z Waiting on the build machine: the tests were queued at 07:09Z and are first in line, behind other agents' runs. The README and the changes entry are written and committed, not pushed (a push would not disturb the run, but the tested commit is ef500617).
- 2026-12-23T07:35Z The tests pass on the build machine (run 20261223-070930-bce3 at ef500617, x86_64): 36 of 36 in the package, 17 of them the folders' own (I wrote 18 here earlier; it is 17).
  - All seven cases of the brief, and the hostile ones: a pipe, a folder, an unreadable file and 5 MB in the file's place; links in a loop; changes to the file, the folder, one above it and a link.
  - Measured: the first value 0.6 to 2.8 ms after the watch, which returns at once; 6 values in a second of constant changes; one wakeup in 2 seconds at rest.
  - The branch's head is 7d5ea539c, main merged in. In the package only its README differs from what was tested.
  - Not verified: aarch64, a real account with the file T493 writes, an old account on the image, and Files itself using it.
- 2026-12-23T07:35Z The diff is read and accepted. 36 of 36 of the package's tests passed on the build machine (x86_64).
  - It is judged on the hosted machines, both processors, in one run with the canvas zoom fix (T674), and lands as its own commit with a line in D228.
- 2026-12-23T08:29Z The standard folders are on main at 09edf4a7; run 51278129413 green, its 17 tests passed on both architectures. D228 has one more line: a value that is only files needs no helper.
- 2026-12-23T08:31Z Correction by the coordinator: main has Documents and Downloads. Projects is T689's; the landing commit's title names it too early.
- 2026-12-23T08:58Z checked: Supply Files with the current account’s Documents and Downloads locations. Handle missing configuration, redirected folders including a nested one, and entries that resolve to Home or lie outside it.
- 2026-12-23T08:58Z The base system's half is on main (c972fac7a, T493), 2026-12-23: a new account now has Documents, Downloads and Projects.
  - What is left here: Files read on a new account in that image, and the test that counted too many wakeups at rest, whose cause is being measured.
- 2026-12-23T10:18Z Correction: the run of ef500617 on the build machine was on aarch64, not x86_64 as written above. That machine is arm64 only. So what that run did not show is x86_64.
  - The at-rest test on main can fail when the tests' output is written into the temporary folder: the test's fault, not the source's. Its replacement is e47d1cbd3; the measurements are in T689's log.
- 2026-12-23T11:16Z checked: Agree on the interface with Apps before binding it. Verify exact folder identity, fallback on an old account and behavior on a new account with OS T493. Keep the first Files listing independent of a slow read.
- 2026-12-23T11:16Z done

## Result

On main (the reader itself earlier, its tests' last branches as de4e7f92). An app reads the person's own Documents, Downloads and Projects folders, whatever they were renamed or moved to, without waiting for a slow disk. All 45 tests pass on both processors, and Files uses it (T716).
