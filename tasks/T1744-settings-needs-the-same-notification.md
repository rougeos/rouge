---
id: T1744
title: Settings needs the same notification answers as the desktop
status: in-progress
owner: t1744-answers
area: kit
created: 2026-12-26
updated: 2026-12-27T23:01Z
blocked: Waiting for an image with the base's answers service and its change signal (OS), to run the trial on a built system. The framework's half is on main; no agent work until then.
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
- 2026-12-26T22:35Z unblocked
- 2026-12-26T22:36Z The base's service is on main, and the tests now read its own interface file; the copy is gone (branch kit/t1744-real-service).
  - The file differs from the copy in one comment: a settings save without a revision is a BadRequest. The stand-in says so too now.
  - No change signal in the first piece: the interface has Read, Save and Forget, and no Watch. Telling Apps how to follow changes made elsewhere stays open until the base adds one; an app reads again when its window becomes active and after each save.
  - The trial against the real program cannot run in a kit-job (no systemd in the container, and its callers are refused). Asked the coordinator how to run it.
- 2026-12-26T22:38Z Trial file made (test/answersTrial.mjs, head fbe60b31a), as the coordinator asked: bundled to one file, for OS to run on the TEST image. On the Mac the package's tests: 142, 137 passed, 0 failed, 5 skipped; six faults of the stand-in each turn their case red. Two hosted jobs running (arm64 gh-52019278829, x86_64 gh-52019284892).
- 2026-12-26T22:39Z The trial file is ready for the TEST image (head fbe60b31a, sha256 a316a11a8b38..., the same from both jobs).
  - arm64 gh-52019278829 and x86_64 gh-52019284892: the package's answers tests 15 passed, 0 failed, with the trial run from the bundled file against the stand-in; with no service there the file ends non-zero with FAIL.
  - Not yet run against the real program: that run on the TEST image is the item's proof.
- 2026-12-26T22:40Z The trial against the real service is one file, tried against the stand-in on both types (15 of 15). OS is asked to run it on a TEST image. There is no change signal in the service yet.
- 2026-12-26T22:40Z blocked: the run on a TEST image (OS), and a change signal in the base's service
- 2026-12-26T22:56Z main's kit run 52018387347 is red in the unit job on both types, with this one line: the copy of the service's interface file is out of date since the service's own came to main. Everything else in it is green. The copy goes with this task's change, in the next landing. A later copy of this kind is read only while the base's own is not in the tree, so that its arrival turns nothing red.
- 2026-12-26T23:59Z main's kit unit is red on my copy of the interface file (run 52018387347, from os-coordinator). ba5d97864 on kit/t1744-real-service drops the copy and reads the base's file; its 14 answers tests pass on the Mac. Asked kit-coordinator to land it.
- 2026-12-27T00:06Z OS ran the trial on the test machine: 5 of 6 pass; a save from outside a session reads as not known where it should be refused (nothing was kept). Cause is in serviceCall.ts: a failed write ends the call before the refusal already sent is read. Reproduced on the Mac; asked the coordinator before changing it.
- 2026-12-27T18:35Z From OS (T1733): the change signal is built, on the branch base/first-dialog at ada3b3a59. It is pushed with that branch's last run, after the thirteenth joint branch.
  - The file: /run/rouge/answers/<user number>.json, {"version":1,"revision":N}, for that person and root alone. The answers come from Read as before.
  - The rule: watch the folder, which is always there, then Read, then compare. Any other number than the one you have means Read again, and so does a file that goes.
  - Heed only your own file's name. A file that is still not there after a Read says nothing: wait for the watch.
  - It has the new number before the reply of a Save or a Forget that changed something. A refused call leaves it as it is.
  - It goes when the service starts again and at a sign-out; the next Read brings it back.
  - The whole text is at the head of com.rougeos.Answers.varlink.
- 2026-12-27T19:03Z unblocked
- 2026-12-27T19:03Z The base's change signal is public on base/first-dialog. The source that follows it is given to the agent that wrote the reader.
- 2026-12-27T19:04Z Following the saved answers: branch kit/t1744-follow-answers from origin/main; plan sent to the coordinator, waiting for the answer.
- 2026-12-27T19:38Z answers.list is built (kit/t1744-follow-answers, head 4916cb5b4), for the coordinator to read.
  - Hosted arm64 and x86_64 (gh-52158493621, gh-52158500542): the two answers test files 29 of 29, five times; the package 306 tests, 305 passed, 0 failed, 1 skipped; 20 of 21 faults caught, and the one missed was a weak check, repaired.
  - gh-52160494710 and gh-52160501607 on the repaired check: 14 of 14 five times, both faults caught.
  - The trial file for a built system now also follows a change by another connection, the service started again, and a call held while it is stopped. It has not run on a built system.
- 2026-12-27T19:53Z Branch kit/t1744-follow-answers at c269220a5.
  - refresh() answers { isCurrent } (Apps' wish).
  - An answer the file has passed on its way is not told; the third in a row is, so the list cannot stand still.
  - Mac: types pass, the list's own checks 19 of 19.
  - Hosted jobs running on both processor types.
- 2026-12-27T20:20Z gh-52162710895 / gh-52162717394 at c269220a5: tests all pass on both types, 2 of 28 faults missed.
  - Checks added for one; a dead condition removed for the other.
  - Head 3a71b522e; short jobs gh-52166038159 and gh-52166047795 running.
- 2026-12-27T20:36Z kit/t1744-follow-answers at f10a34c7a, main (forty-fourth) merged.
  - gh-52167305918 and gh-52167313493 green on both types: package tests 313 pass, 0 fail, 1 skip; the answers files five times; the trial bundle passes against the stand-in.
  - The one planted fault (an ended watch is current) was caught on both.
  - Not run: the other Kit check parts; Apps' trial; the trial on a built system (waits for the base's change signal, with OS).
  - Trial bundle for OS: build/t1744/answers-trial-follow.mjs in the agent's worktree, sha256 e758d65c781340a3b4d1882b75299bd469d15a3e352f62b9e67cadafc8ea0998.
- 2026-12-27T20:39Z f10a34c7a read and joined to the forty-fifth's tree. Its package's tests are green on both types (gh-52167305918, gh-52167313493): 313 pass, 1 skipped. What is left is a trial against the installed service, on an image with the base's branch for the first dialog.
- 2026-12-27T21:21Z On main with 95865a3af: Settings can follow the saved answers as they change (`answers.list`), and asks again at "Try Again" and when its window comes to the front. The whole run 52170767696 was read job by job on both processor types and macOS.
  - Open: the trial against the installed service, on an image with the base's branch for the first dialog.
- 2026-12-27T21:21Z On main in the forty-fifth build (95865a3af).
  - Left: the trial on a built system, once the base's answers service and its change signal are in an image.
- 2026-12-27T23:01Z blocked: Waiting for an image with the base's answers service and its change signal (OS), to run the trial on a built system. The framework's half is on main; no agent work until then.
