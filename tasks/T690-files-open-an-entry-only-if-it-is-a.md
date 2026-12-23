---
id: T690
title: Files: open an entry only if it is a regular file, with no link followed
status: done
owner: t641-rename
area: kit
created: 2026-12-23
updated: 2026-12-23T11:08Z
---

## Goal

An app opens a file by its place in a folder and is sure of what it got: a regular file, read only, not something a link leads to.

Files' thumbnails, Quick Look and Preview each hand an open file to the picture helper (T675, T681). Between listing a folder and opening an entry, the entry can become a link, a pipe or a device. Node's own calls cannot look at an entry before reading it on every processor.

One operation in @rouge-kit/fs, beside the rename that never replaces (T641), so that each app does not write its own.

## Done when

- [x] The interface is written first and agreed with the apps side: what it takes (a folder held open, a name), what it gives (an open file and its size), and each way it refuses
- [x] The type is checked before the entry is opened for reading, and no link is followed; checks swap the entry for a link, a pipe and a folder in between
- [x] Linux on both processors and macOS, landed on main; Files uses it

## Log

- 2026-12-23T08:08Z started: The interface is written and sent to the kit coordinator, the apps side and the Quick Look work, before any code: openRegularFile(directory, name) in @rouge-kit/fs, and the same operation in Rust. It gives an open file and its size, or says what refused: not a regular file (a link, a folder, something else), missing, not a single name, or the system's code. On Linux the entry is pinned and its type read before anything is opened for reading. macOS has no such pin in its public manual, so a device swapped in at that moment could be opened there, never read; the README will say so.
- 2026-12-23T08:09Z The interface is written a second time, after the kit coordinator settled what it gives: an OpenFile (a descriptor and close), the one type Quick Look and the picture call also take, with the file's identity, size and times as it was opened.
  - The caller closes it; nothing is left open by any other answer.
  - Two answers are awaited before code: the readers' word on it, and whether a Mac may open and close a device swapped in at that moment (never read), since its public manual has no way to pin an entry. On Linux no pipe or device is ever opened.
- 2026-12-23T08:09Z blocked: waiting for the readers' word on the interface, and for T641 to land
- 2026-12-23T08:09Z The kit coordinator accepted the interface, with these answers:
  - What the call read is given as facts (dev, ino, size, mtimeNs, ctimeNs), to compare after the decoding.
  - An open file that is dropped without close is closed when it is collected, with one line in development.
  - What was found instead of a file (link, folder, other) stays only if Files treats a link differently from a folder; asked of the apps side.
  - Linux keeps the strict promise and never opens a pipe or a device; the Mac's weaker one is accepted and goes in the README.
  - Code starts once T641 is on main and the Files trial has been read.
- 2026-12-23T08:09Z blocked: waiting for T641 to be on main, for the Files trial's findings, and for the apps side's word on naming what was found
- 2026-12-23T08:09Z The apps side agrees with the interface, so it is settled.
  - What was found instead of a file is dropped: Files declines a link, a folder and anything else alike, and the answer is notRegular alone.
  - A check is added at their word: closing twice must not close a descriptor that was given to something else in between.
  - The Files trial, first cases (Linux arm64, throwaway files): pinning an entry and reading it through the pin works, and a changed file and a changed folder were noticed. It runs again on Linux's own storage, with the swaps.
- 2026-12-23T08:09Z checked: The interface is written first and agreed with the apps side: what it takes (a folder held open, a name), what it gives (an open file and its size), and each way it refuses
- 2026-12-23T08:09Z blocked: waiting for T641 to be on main and for the rest of the Files trial
- 2026-12-23T08:09Z The interface as settled, in @rouge-kit/fs:
  - openRegularFile(directory: FileHandle | number, name: string or bytes) gives a promise of one of these, by kind.
  - opened { file: OpenFile, facts }: OpenFile is { fd, close }; facts are dev, ino, size, mtimeNs and ctimeNs as it was opened, each a bigint, named as Node's fstat names them.
  - notRegular: a link, a folder, a pipe, a socket or a device. missing: no entry has the name. invalidName: not one entry's name. failed { code }: the system's code. No answer holds a path, and only opened leaves anything open.
  - The caller closes the file. A second close does nothing and never closes a descriptor given to something else meanwhile. A file dropped without close is closed when it is collected, with one line in development.
  - In Rust: kit_core::fs::open_regular_file(directory, name) gives a File, or the same reasons as an error.
  - Linux: the entry is pinned without being opened, its type read from the pin, and only a regular file is then opened for reading, through the pin; without /proc it answers failed with ENOSYS.
  - macOS: the type is read by name, the entry opened without following a link and without waiting, and its type read again. A pipe or a device swapped in between is opened and closed, never read.
- 2026-12-23T08:09Z The Files trial is read (Linux arm64, a memory file system, throwaway files): eight checks passed with the same way of pinning.
  - Swapping the entry for a link, a folder or a pipe just before the pin opened nothing for reading and did not hang.
  - Not tried there: a real device, x86_64. The trial's code is not taken over.
- 2026-12-23T08:09Z blocked: waiting for T641 to be on main
- 2026-12-23T08:30Z started: T641 is on main (9503a59c), so the code starts, on the branch kit/t690-open-regular-file.
- 2026-12-23T08:31Z unblocked
- 2026-12-23T08:35Z The operation is written and pushed: kit/t690-open-regular-file at 92e649429 (Rust, the Node binding, the package, its checks). Only type-checked so far.
  - Remote job 20261223-083454-ab60 waits in the line. It runs every check, and two versions that are wrong on purpose: one opens by the name again after reading the type, one opens first and reads the type after. The checks must catch both.
  - A file is closed by our own module and not by Node, which is expected to warn, in the worker where an app runs, about a descriptor it did not open; the job shows whether it does.
- 2026-12-23T08:35Z The documents are written: the package's README with the Mac's limit, the entry in changes.md, a pointer in the app guide.
  - Asked the kit coordinator whether the macOS job may run all the tests of the package, and not only the rename's; the workflow file is not changed before the answer.
- 2026-12-23T08:36Z The kit coordinator agreed: the macOS job's step runs all the tests of the package, under the name macos.fs. Committed and pushed with the documents; nothing names the old step any more. The remote job in the line checks the code of the commit before, which has not changed.
- 2026-12-23T08:50Z Remote job 20261223-083454-ab60 (arm64) ended red, for two faults in the checks and one test of another package; the operation itself passed.
  - Rust: the four crates 268 passed, 0 failed. Both versions wrong on purpose are caught.
  - Node does warn, in a worker, about closing a descriptor it did not open, so the module closes the file itself.
  - Two checks of the package are rewritten: one expected a number to be given again at once, the other hardly ever met the change it was about.
  - A timing test of the standard folders (T660) failed in the workspace's run; this branch does not touch it, and the kit coordinator knows.
  - Job 20261223-085046-aa49 runs everything again at ccd22ed7c.
- 2026-12-23T09:22Z Remote job 20261223-085046-aa49 (arm64) found a real fault: closing a file a second time while the first close still runs threw, instead of doing nothing. Fixed in the native module (2f74fed4a).
  - The check of an entry that keeps changing now meets what it is about: of 3,000 opens about 420 gave the right file, 2,300 were refused, 260 found nothing; never the wrong file.
  - All the other checks of the package passed ten times of ten.
  - The timing test of the standard folders (T660) passes alone and fails beside the rest of the suite; the kit coordinator has the figures.
  - Job 20261223-092153-a783 runs everything again.
- 2026-12-23T10:00Z The preview work (T706) asked for a Linux module of 2f74fed4a: there is none before job 20261223-092153-a783 has run (place 7 of 13 in the line). It will be told the result.
- 2026-12-23T10:06Z main is merged into the branch at the kit coordinator's word, for the joint run: the new head is dd484193a. Two conflicts, both sides kept in each (the macOS job's two steps, two types beside each other).
  - The type-check and the plain Node tests of the framework package pass; the operation's code is the same as at 2f74fed4a, whose job 20261223-092153-a783 still waits in the line.
- 2026-12-23T10:17Z Remote job 20261223-092153-a783 (arm64, 2f74fed4a) proves the code: the package 21 of 21, ten times of ten and on one processor; the fix of the second close holds; the macOS step runs on Linux as written and compiled.
  - The head for the joint run, dd484193a, has the same code of both operations and merges clean with main.
  - The job ended red for one test of another package (standard folders, T660): it fails whenever that package's whole suite runs on the remote machine, and passes alone. The kit coordinator has the figures.
  - Still open: x86_64 and a Mac; the joint hosted run shows both.
- 2026-12-23T10:17Z checked: The type is checked before the entry is opened for reading, and no link is followed; checks swap the entry for a link, a pipe and a folder in between
- 2026-12-23T11:08Z checked: Linux on both processors and macOS, landed on main; Files uses it
- 2026-12-23T11:08Z done

## Result

On main as 21331ffa1. An app opens an entry of an open folder only if it is a regular file: no link is followed, and nothing that takes the name in between is opened. Checked on Linux on both processors and on macOS. Files uses it with the apps' own change (T706, T707).
