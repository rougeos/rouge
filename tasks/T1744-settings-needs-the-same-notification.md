---
id: T1744
title: Settings needs the same notification answers as the desktop
status: in-progress
owner: t1744-answers
area: kit
created: 2026-12-26
updated: 2026-12-26T18:22Z
blocked: Accepted at 86cf7cd48, goes in with the next build. Waits for the base's service on main: then the tests run against the real program in a hosted job, and read its own interface file in place of the copy.
parent: T1733
---

## Goal

Settings needs a public Kit interface to read notification choices for the current account and save one change against the revision in OS T1733. Reuse the desktop receiver’s connection where possible. The desktop and Settings must agree about what is saved.

Example. Settings reads an app’s answer. The app is removed and reinstalled before the person presses the switch. Return Changed for the previous revision so Settings can read again. A dropped reply also requires another read.

## Done when

- [x] Expose the distinction between unanswered, refused, allowed and unavailable. Keep the account revision exact. A changed answer and an uncertain reply can both be distinguished from success.
- [ ] Check the new methods against the OS reader. Tell Apps how to follow changes from another window or the desktop when the change signal is available.

## Log

- 2026-12-26T17:48Z Taken. It becomes a small part of the framework's system package, beside the one for installed apps, and speaks to the base's service directly.
  - A save ends in one of three: kept, refused with a reason (the answers changed since is one), or not known, after which the app reads again and never repeats the save by itself.
  - It waits for the base's final interface (T1733).
- 2026-12-26T17:49Z The base's interface is final for its first piece, so this can be built. The number that tells whether the answers changed is one for the person: a switch in Settings can be refused because of another app's answer. Read again, show it, and let the person press again.
  - It starts after the thirtieth build has landed; the service itself is still being written.
- 2026-12-26T17:57Z For the later change signal, a case from Apps' trial: while Settings stays in front, an answer that is gone meanwhile (the app was removed) is still shown until the next press, which is then refused and read again. The signal has to cover it.
- 2026-12-26T18:05Z assigned: t1744-answers
- 2026-12-26T18:05Z started
- 2026-12-26T18:08Z Plan sent to kit-coordinator: answersService in kit/packages/system, three-way save result, stand-in held to the interface file. Waiting for the answer.
- 2026-12-26T18:12Z Built on kit/t1744-answers, main merged, for the coordinator to read.
  - answersService in @rouge-kit/system: read, and save with the revision (kept, refused with a reason, or not known).
  - tsc and the package's tests on the Mac: 139 tests, 134 passed, 0 failed, 5 skipped (Linux only). No hosted job.
  - 23 faults put back one by one, each seen red; the service's own interface file, once in the tree, compared (same: green, different: red).
  - Open: a trial with the real service, which is not on main; telling Apps how to follow changes once the change signal exists.
- 2026-12-26T18:12Z checked: Expose the distinction between unanswered, refused, allowed and unavailable. Keep the account revision exact. A changed answer and an uncertain reply can both be distinguished from success.
- 2026-12-26T18:12Z Read and accepted (kit/t1744-answers 86cf7cd48); it goes in with the next build.
  - 134 of 134 tests that run on a Mac; 23 faults put back, each caught. A save is kept, refused with a reason, or not known, and is never sent twice.
  - Open: the same against the real service, once the base has it on main (T1733). The copy of its interface file goes then, and the test reads the base's own.
- 2026-12-26T18:12Z blocked: the base's answers service on main (T1733), for the trial against it
- 2026-12-26T18:12Z blocked: Accepted at 86cf7cd48, goes in with the next build. Waits for the base's service on main: then the tests run against the real program in a hosted job, and read its own interface file in place of the copy.
- 2026-12-26T18:22Z From Apps' trial: an answer that says a word, or an app, twice is now none (not read, or not known). One new case, red with either check taken out; the package's tests on the Mac: 140, 135 passed, 0 failed, 5 skipped (Linux only).
- 2026-12-26T18:22Z Apps tried it: 31 of 31 cases on their side (T1743). One addition from it, read and accepted: an answer that says the same thing or the same app twice is no answer (ddf5db754).
