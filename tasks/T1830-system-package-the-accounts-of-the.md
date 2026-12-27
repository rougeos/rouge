---
id: T1830
title: System package: the accounts of the computer, for Settings
status: done
owner: t1830-accounts
area: kit
created: 2026-12-26
updated: 2026-12-27T08:15Z
parent: T1813
---

## Goal

Settings shows the people who use the computer and changes their accounts. The base offers a file to read and a socket to ask (T1813); this is the part between them and the app.

The apps' coordinator tried ten cases with two windows. When rights changed, both windows took their edits away. When an older reading arrived late, it brought back a row that had been hidden and a wrong count.

Example: an administrator has Settings open twice, and somebody takes the right away from them. Both windows lose the other people's rows at once, and a slow earlier reading does not bring them back.

A password goes to these calls through the field of T1825, never through the app's code. It starts when the base's interface file is on main.

## Done when

- [x] The package reads the accounts file as one reading for every window of an app; a missing, unreadable or half-known file is unknown and takes the old rows with it
- [x] An answer of an earlier reading, or of a watch that has ended, never replaces a newer one; seen red
- [x] Each call of the base's interface but the two of the new recovery key (stage 4, its own task) is there with its answers: done, refused with its reason, not known; nothing is sent again by itself and no time limit of ours cuts a removal short
- [x] A stand-in for tests; the tests read the base's own interface file

## Log

- 2026-12-26T23:01Z Settled by the base's coordinator, before any code: where the reader's own record or rights cannot be read, or the new file cannot be written, the old file is taken away. A file that is there has exactly one row marked as the reader's own. A revision is a whole number from 0 to 2^53 - 1. A file that breaks one of these counts as one that cannot be read.
- 2026-12-27T06:10Z assigned: t1830-accounts
- 2026-12-27T06:11Z started
- 2026-12-27T06:11Z Read the interface and its examples, the network state follower and family.ts. Branch kit/t1830-accounts from main. Plan for piece 1 sent to kit-coordinator.
- 2026-12-27T06:15Z Piece 1 written and pushed (913b1c1b7, kit/t1830-accounts): accounts.list, the follower shared with the network state, startFakeAccounts. 13 new tests pass on the Mac; 12 faults put back, each caught. Waiting for the hosted job gh-52067627434 (types and the package's tests on Linux).
- 2026-12-27T06:19Z Hosted job gh-52067627434 (Linux, arm64, at 913b1c1b7): types pass; 256 tests, 255 pass, 0 fail, 1 skipped; the 12 faults each turned their test red there too. Piece 1 is ready for kit-coordinator's review; not on main. Piece 2 (the calls) waits for their word.
- 2026-12-27T06:19Z Apps asked (T1976) that a call end only after the list was read again, also when nothing changed. Noted for piece 2: each call awaits the follower's refresh() on every end.
- 2026-12-27T06:26Z Piece 2 written on kit/t1830-calls (from kit/t1825-calls c2dc8f91e with piece 1 merged): change, remove, setAdministrator, add, the reread after each call, the stand-in's socket. 57 tests of the four files pass on the Mac (1 skipped, Linux only); putting faults back now. The one skip in piece 1's job was 'real units: the service manager's own count' (no service manager in the job's container, gh-52068105358).
- 2026-12-27T06:31Z Piece 2 pushed (93d7eb6f6, kit/t1830-calls). Hosted job gh-52068775423 (Linux, arm64): types pass; 283 tests, 282 pass, 0 fail, 1 skipped; the 11 faults each turned their test red. Not on main; it goes after kit/t1825-calls, which is with outside readers.
- 2026-12-27T06:38Z Piece 2 accepted with one change, made: a call waits two seconds at most for the list, through one reread() in stateFile.ts that the network's calls use too. 3 faults red on the Mac. One network test (folder gone) failed once in a loaded run of six files on the Mac, and passed 6 of 6 alone since. Waiting for kit/t1825-calls to settle, then merge and hosted job.
- 2026-12-27T06:44Z reworded item 3 of 'Done when'; it was: Each call of the base's interface is there with its answers: done, refused with its reason, not known; nothing is sent again by itself and no time limit of ours cuts a removal short
- 2026-12-27T07:37Z Merged kit/t1825-calls (2a519c14e) into kit/t1830-calls and added the stage 2 words (types' comments, package README); head adaf5d7a6. Jobs gh-52076125497 (arm64) and gh-52076134618 (x86_64): types, the package's tests, parts password and password-call. On the Mac, under a loaded run of six test files, one folder-watch test fails now and then (piece 1's or the network's); alone each passes.
- 2026-12-27T07:44Z Piece 2 is read after its merge with the password calls and joined for the thirty-ninth version: every change of an account, each call ending once the list has been read again. Its own jobs on both processor types and the whole runs are on the way.
- 2026-12-27T07:49Z The whole run's first try was stopped: the password calls' check still expected the service's own field names. Repaired on the branch and joined; the whole runs go on kit/joint-39-4.
- 2026-12-27T07:54Z Piece 2 ready at 8852670f1 (kit/t1830-calls). gh-52076927213 (arm64) and gh-52076937804 (x86_64) passed: types of the whole tree; 286 package tests, 285 pass, 0 fail, 1 skipped; parts password-call 36 PASS and password 34 PASS, no FAIL or UNJUDGED. The first run of both was red on one line: the parts' check expected the service's field names.
- 2026-12-27T08:15Z checked: The package reads the accounts file as one reading for every window of an app; a missing, unreadable or half-known file is unknown and takes the old rows with it
- 2026-12-27T08:15Z checked: An answer of an earlier reading, or of a watch that has ended, never replaces a newer one; seen red
- 2026-12-27T08:15Z checked: Each call of the base's interface but the two of the new recovery key (stage 4, its own task) is there with its answers: done, refused with its reason, not known; nothing is sent again by itself and no time limit of ours cuts a removal short
- 2026-12-27T08:15Z checked: A stand-in for tests; the tests read the base's own interface file
- 2026-12-27T08:15Z done

## Result

On main with the thirty-ninth version of the desktop (ae8d13980).

An app of ours such as Settings reads the computer's accounts as one list for all its windows. A file that is missing or cannot be read is "not known", and the old rows go with it.

Every change of an account is one call: names, language and keyboard, a password, removing somebody, administrators, adding somebody. Each call ends as done, refused with its reason, or not known, once the list has been read again. Nothing is sent again by itself.

Not tried yet: the real service, which comes with the base's next stages, and a real Settings page. The new recovery key is a task of its own (T1984).
