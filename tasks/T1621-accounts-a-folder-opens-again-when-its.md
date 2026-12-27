---
id: T1621
title: Accounts: a folder opens again when its last seconds were lost in a power cut
status: done
owner: t1482-agent
area: os
created: 2026-12-26
updated: 2026-12-26T20:38Z
parent: T1482
---

## Goal

After a power cut, a person can always sign in, even when the last seconds of their folder cannot be read back.

A folder keeps a short record of what was written last. After a power cut that record is played back at the next sign-in. If it is damaged, the folder does not open today, although the files are there, and nobody but us could repair it.

It is very rare. A reading of the code on 2026-12-26 found an order of events that could bring it about, and a worn disk could too.

The way: when a folder does not open for this reason and for no other, the record is set aside once, the folder opens as it was a few seconds before the cut, and the person is told that the last changes may be missing.

## Done when

- [x] A test damages the record of a folder, and the next sign-in opens it and says that something may be missing
- [x] A folder that does not open for any other reason is left as it is, untouched
- [x] Nothing is set aside without a copy or a line in the system's log that says what was done

## Log

- 2026-12-26T12:29Z started
- 2026-12-26T12:29Z Tried by hand on a loop file system: a folder's log that cannot be played back can be told from other failures and set aside, and the file system then mounts. The half page goes to the coordinator; no code yet.
- 2026-12-26T14:09Z Waits for the tests of the change before it (T1482) on the loaded build machine; its half page comes after that.
- 2026-12-26T14:42Z blocked: Waiting for the coordinator's go on the half page; no code yet.
- 2026-12-26T14:45Z started
- 2026-12-26T14:59Z unblocked
- 2026-12-26T14:59Z Built and committed on base/log-replay, not pushed. Root tests: a damaged log is set aside and the folder opens with its last commit, also where the service ended between the command and the mount; a folder that fails otherwise is byte for byte unchanged. Unit tests: 231 pass. The field in the answers of the two sockets has no end-to-end test.
- 2026-12-26T15:00Z The folder opens again after a cut that damaged its log of last writes: written, with root tests, on a branch.
  - The person is told by a small file for the session that the desktop reads, not by the sign-in's answer, which nobody would see. That part is being changed. Both outside readings follow.
- 2026-12-26T15:03Z Way of telling changed as the coordinator ruled: a file for the session (/run/rouge/notices/<uid>.json), not a field in the sign-in's answers. Committed on base/log-replay, not pushed. Unit tests 231 pass, the two root tests of the log pass. The image test O33 is written and not yet run.
- 2026-12-26T15:09Z OS coordinator: the way the person is told is written and read (4c95cca42, not pushed): a small file for the session, made before it starts, gone at an ordinary sign-out; kept over a crash until then. The desktop's part is T1702.
  - Both outside readings are running from that commit. It lands after the joint branch, with a full run; the test on the image (O33) has not run yet.
- 2026-12-26T15:24Z OS coordinator: both outside readings are done. One list of repairs is with the author.
  - The log is set aside only when the kernel itself names it as what cannot be read.
  - The session's file is written at every sign-in and says yes or no.
  - More tests: an undamaged log is played back as ever, and a disk with read errors is left alone.
- 2026-12-26T16:06Z Waiting for the build machine's shared heavy lock (held by other work) to finish the root tests of the review's repairs.
- 2026-12-26T16:18Z The review's repairs are committed on base/log-replay, not pushed. On the build machine: 232 unit tests, the 15 folder root tests and the space root tests pass; one of those failed once when the machine lost a device node and passed alone. The image test O33 has not run.
- 2026-12-26T16:33Z Read whole and accepted by the OS coordinator: e5e5e0311 and c09fd569e on base/log-replay. It goes into a joint branch with the waits after wrong passwords (T1307) and the first account (T863), after the first joint branch is on main. Its image test O33 runs there for the first time.
- 2026-12-26T18:14Z blocked: Finished and accepted. In the joint branch, whose full run is under way (51987783958); closes when that lands.
- 2026-12-26T19:21Z The joint branch's full run is read (51989069045): 316 results, 306 pass, 6 recorded, 4 red, all four in the desktop's test group and all for the checks' own expectations: the sign-in screen's password field, and windows that now come back after a sign-out. The checks are changed to look for exactly that; their group runs once more, then the branch lands.
- 2026-12-26T20:38Z checked: A test damages the record of a folder, and the next sign-in opens it and says that something may be missing
- 2026-12-26T20:38Z checked: A folder that does not open for any other reason is left as it is, untouched
- 2026-12-26T20:38Z checked: Nothing is set aside without a copy or a line in the system's log that says what was done
- 2026-12-26T20:38Z done

## Result

On main with the second joint branch. Its full run: 316 results, and the four that were red (our own checks of the new desktop) are green since.

A folder whose last writes were damaged by a power cut opens again, and the person is told that something may be missing (Kit's half is T1702). A folder that does not open for another reason is left untouched.
