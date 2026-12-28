---
id: T1516
title: Lock: the compositor takes the password and has it checked (T1276, step 3)
status: done
owner: kit-coordinator
area: kit
created: 2026-12-24
updated: 2026-12-27T22:00Z
parent: T1276
---

## Goal

The desktop is locked and opened again with the person's password.

The lock itself is on main (T1360), and so is the account service's check (T1305). This piece joins them: the compositor takes what is typed, asks the service, and opens on "right".

The design is in `desktop/compositor/docs/proposals/lock-and-sign-in.md`, sections 4 to 6 and the third step of section 12.

It begins once the session has its own unit on main (T1317): the service answers the leader of a login session, and only there is that the compositor.

The lock screen's approved look comes later, with a program of its own (step 5). Here the cover shows a field with dots and three signs.

## Done when

- [x] The compositor collects the password itself, dead keys included, in one block that is zeroed as the page says, and nothing that was typed is in a log at any level
- [x] It asks the account service, and each answer of the contract is shown; an answer that comes after a sleep, after Escape or after 45 s opens nothing
- [x] The screen can be locked by hand, and never where the password could not be checked
- [x] Both outside readers have read it, and each finding is settled
- [x] Seen on an image: locked, a wrong password, the right one, open again

## Log

- 2026-12-24T23:21Z blocked: Begins once the session has its own unit on main (T1317, area os): the account service answers only the leader of a login session, and only there is that the compositor. The brief is written.
- 2026-12-25T05:16Z unblocked
- 2026-12-25T05:16Z assigned: lock-password
- 2026-12-25T05:16Z The session's own unit is on main (T1317, ab7a8fe60), so this begins. First a design note to the coordinator, then the code, then both outside readers.
- 2026-12-25T05:21Z started
- 2026-12-25T05:23Z The brief, the design page, the account service's contract and the key's way through the compositor are read. The design note is with the coordinator; no code before the answer.
- 2026-12-25T05:24Z The coordinator has read the design note and accepted it. What it settles:
  - What is typed lies in one block, and only the main thread ever holds it. The thread for the connection only connects. This is simpler than the page, which is corrected.
  - The account service is asked to say one line when it admits the compositor, so that the screen is never locked where nothing could open it.
  - The key to lock is Control-Command-Q, as on the classic Mac (D63), the coordinator's pick until the owner says otherwise.
  - A person's own compose file does not count at the lock, as it cannot at the sign-in.
- 2026-12-25T05:31Z The first commit is on the branch and checked on the build machine (225852384).
- 2026-12-25T06:03Z The password at the lock is on the branch with its checks (e27e22759), main merged in.
  - Clean on the build machine: clippy, 377 unit cases, lock_password on both painters, lock_check.
  - Now running: the faults, one by one, and trials of the real 45 s, a core and the compose table's cost.
- 2026-12-25T06:21Z The coordinator has read the branch and accepted it, with small changes. They are in d1d50946f.
  - The faults put back so far were each seen to turn their check red, on the build machine and in two hosted jobs. Three faults of those jobs were never put in, as the script overwrote its own variable. They run again now.
  - The first whole check (51736429404, on e27e22759) had one red line on each processor type: a check of mine that a hosted machine's own rule makes red. It is rewritten.
  - Running now, on d1d50946f: the whole check on both processor types, the last faults, and the framework's tests of the changed package.
- 2026-12-25T06:22Z Read whole by the coordinator and accepted at d1d50946f, with its last checks still running.
  - Two corrections went in: the environment cannot lead to a table of sequences of the person's own, by any of the four ways that the library knows; and an order to lock ends no check, whoever gives it.
  - The first outside reader has it now. The second reads from the 26th on, or as the owner answers T1487. It does not land before both.
- 2026-12-25T06:33Z The first outside reading (Gemini) is done, and each finding is checked in the source by the coordinator.
  - No way was found to open the lock without the right password.
  - Twelve points are taken, all on code that is not on main yet, and go into one more commit. The rest is not taken, with the reason given to the agent.
  - The second outside reader gets the head after that.
- 2026-12-25T06:33Z The first outside reading: twelve points, taken.
- 2026-12-25T07:14Z Both whole runs on the final head 4c2b1659a are read by the coordinator, job by job.
  - Desktop run 51743008946: 6,244 checks on each processor type, none failed, none unjudged. The only new steps beside the fifteenth build's are its own three (typed_log, lock_password, lock_check).
  - Kit run 51743012639, arm64: every part passes, with the fifteenth build's counts.
  - It still lands only after the second outside reading, and after the sixteenth build is on main.
- 2026-12-25T07:17Z The last head, 4c2b1659a, has its whole check, and is handed to the coordinator.
  - desktop run 51743008946: 4 of 4 parts on arm64 and on x86_64, 6,244 PASS lines a type, 0 failed, 0 unjudged; 380 unit tests on each.
  - kit run 51743012639 (arm64): every job that ran is green, 0 failed; 4 points of the launches unjudged on the hosted machine, not of this piece.
  - Open: the step lock_password with gles takes about 30 s in the workflow, and the check's table says 9.
- 2026-12-25T07:18Z The agent's report is read and the piece accepted as built: 4c2b1659a, with every fault it was asked to put back caught but for one point that is read only (a clock that cannot start).
  - What comes next, in this order:
  - After the sixteenth build is on main, main is merged in, one time in the check's table is corrected, and both whole runs go again.
  - The second outside reading is done on that head (T1487, or 26 December).
  - Then it lands. The menu bar's own line for locking is a piece of its own after it.
- 2026-12-25T07:53Z assigned: kit-coordinator
- 2026-12-25T07:53Z The sixteenth build is merged into the branch by the coordinator (072488219), and the check's time for lock_password with gles is what the workflow measured, 30 s. Two conflicts, both plain.
  - Read for what the two pieces mean together: an order to lock ends a drag, which a check holds already, and Escape at the lock goes to the password and to nothing else.
  - Both whole runs go again on this head, on both processor types. It stays off main until the second outside reading (T1487).
- 2026-12-25T08:12Z The desktop run on the merged branch (51750804543, 072488219) is red by one line of about 12,700, on x86_64 only: the frame time with two hundred stuck windows on pixman, p95 5.37 ms where 5.0 is allowed.
  - The same line is 0.8 to 1.3 ms in the three runs before, on both processor types, and 1.2 ms on arm64 in this run.
  - The machine that ran it was slower than the others at everything that takes the processor, 1.3 to 1.5 times. That alone does not explain three times, so it is not put down to the machine yet.
  - The step runs now from this branch and from main in turn, eight times each, on one hosted x86_64 machine (gh-51753232211).
  - Everything else is green: 6,353 checks a processor type and one more on arm64.
- 2026-12-25T08:47Z The red line is the machine's, not the branch's: on one hosted x86_64 machine, this branch and main in turn, eight times each (gh-51754904286), the same step takes 1.04 to 1.06 ms with the branch and 1.03 to 1.07 ms with main.
  - An earlier job (gh-51753232211) ended green and had measured main alone: the branch's build had failed in it. It counts for nothing.
  - The framework run on the merged branch (51750801193) is green on arm64, x86_64 and both macOS versions, 0 FAIL. One check was not judged, the canvas's switch on a slow x86_64 runner; arm64 judged it.
  - The desktop run is not repeated now. The tree that lands gets both whole runs again, after the second outside reading, and lands only on green ones.
- 2026-12-26T05:44Z Merged with main after the twenty-third build (e7e263ddd on kit/lock-password).
  - The password's field is kept for each screen's scale now, as the padlock is.
  - It is being compiled, with the lock's steps, before the second outside reading.
- 2026-12-26T05:57Z The merged branch compiles, and the lock's steps pass on both painters (733 checks, gh-51904438257).
  - A new check sees the field on two screens at two scales, each in its own size (43719b33e). A planted fault turns its four lines red (gh-51905438725).
  - Next: the second outside reading, on this head.
- 2026-12-26T12:35Z The points of the second outside reading are being taken, on 43719b33e. First the checks, seen red on the source as it is; then one small diff to the coordinator before it is run.
- 2026-12-26T12:36Z The points of a second outside reading are taken, few and small. The waits after wrong passwords follow the owner's answer on T1276.
- 2026-12-26T12:38Z The points of the outside reading are written as one diff, with their checks, and are with the coordinator. Nothing of it is compiled or run yet.
  - The build machine takes no job now: 14 GB free, and a run needs 15.
  - The page has the owner's answers of 2026-12-26 (T1276).
- 2026-12-26T12:38Z blocked: Waits for kit-coordinator: the word on the diff, and where its checks may run, as the build machine is short of disk.
- 2026-12-26T12:41Z unblocked
- 2026-12-26T12:53Z The points of the outside reading are taken: 89ee95990 on kit/lock-password.
  - Each new check was red on the source before it. The repaired tree is green on the build machine (arm64): clippy, 385 unit tests, 372 checks with pixman and 41 with gles, 0 failed, 0 unjudged. Three faults put back were caught.
  - The whole run comes with the joint tree (T426, T1041).
- 2026-12-26T12:54Z The page's section 6 has the base's two answers: one count of wrong passwords for an account at both screens, and the recovery key is checked at any time. ed9cdca57, the page alone.
- 2026-12-26T15:26Z checked: The compositor collects the password itself, dead keys included, in one block that is zeroed as the page says, and nothing that was typed is in a log at any level
- 2026-12-26T15:26Z checked: It asks the account service, and each answer of the contract is shown; an answer that comes after a sleep, after Escape or after 45 s opens nothing
- 2026-12-26T15:26Z checked: The screen can be locked by hand, and never where the password could not be checked
- 2026-12-26T15:26Z checked: Both outside readers have read it, and each finding is settled
- 2026-12-26T15:26Z On main in 4d1679ffb: the locked screen takes the password; the whole runs 51964774395 (kit) and 51965202683 (desktop) read job by job.
  - Left: seen on an image, with a wrong password and the right one, once the image has this build.
- 2026-12-26T19:00Z Tried by hand on one of the two real machines, on an image with this in it: a wrong password is answered with the cross in the field, and the right one opens. (Read by the OS coordinator.)
- 2026-12-27T22:00Z checked: Seen on an image: locked, a wrong password, the right one, open again
- 2026-12-27T22:00Z done

## Result

On main in 4d1679ffb since 2026-12-26; whole runs 51964774395 (kit) and 51965202683 (desktop).

The locked screen takes the password in the compositor, has it checked by the account service, and was tried by hand on a real machine: a wrong password shows the cross, the right one opens.
