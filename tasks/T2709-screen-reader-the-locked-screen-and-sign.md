---
id: T2709
title: Screen reader: the locked screen and sign-in say what is on them, and sign-in remembers
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T23:24Z
parent: T2603
---

## Goal

With the reader on, the locked screen and sign-in say what is on them: whose password is asked, messages, a wait, Caps Lock. Typing a password is heard only as the plan allows, never a letter.

These are pieces 3 and 4 of kit/docs/proposals/speech-before-sign-in.md. The voice and its line are on main; nothing sends it the screen's words yet.

Sign-in also remembers that the reader was on, so that it speaks by itself after a restart (the owner on T2603, 2026-12-30).

## Done when

- [ ] Each moment in the table of the plan is said at the lock and at sign-in, in the language of the screen, and a new sentence cuts off the old one
- [x] The plan's list of secrets holds: a marker typed or shown is in nothing that the voice was told and in no log line, at the lock the length of a password neither
- [ ] After a restart sign-in has the reader as it was last left, and a computer on which it was never on stays silent
- [ ] Read by both outside harnesses

## Log

- 2026-12-30T03:36Z started
- 2026-12-30T03:38Z Agreed with the base: the bit that sign-in remembers is kept by the account service, one yes or no of the computer's with nobody's name. The last press of the keys counts, wherever it was made, told at that moment.
  - It is read from a file under /run that is there before the first picture; no file means off. Told by a method that takes on or off. Path and method come from the base (T2712).
- 2026-12-30T03:46Z Built on kit/t2709-screen-speaks: say on the lock's line, typing marks, the cover's name under a hung program, the reader kept for sign-in (read from a file named by the environment; told by a stand-in until the account service has its method). Hosted checks next.
- 2026-12-30T04:23Z Handing over to a fresh agent: head abe55a74f4, hosted gh-52675658727 still running (unit, clippy, the new step and the lock and voice steps). The secret checks are written and not yet seen red; workflows and outside review still to do.
- 2026-12-30T04:58Z Built the remembered choice against the base's interface (sign-in and first setup on their own connection, a person's session on the lock's line); repaired the clippy error and step expectations; merged kit/joint-79; head c01b86d944. Hosted checks running.
- 2026-12-30T05:56Z Desktop run 52689106896 green on arm64 and x86_64 (head 6dde90a7cb). All 16 put-back faults seen red. Kit run 52685513222: arm64 green, x86_64 still running.
- 2026-12-30T06:12Z Head 6dde90a7cb. Kit run 52685513222 (313a2f9953, test-only difference) passed every job on arm64, x86_64 and macOS; desktop run 52689106896 passed. The outside readers' prompt is regenerated; the harnesses are not started.
- 2026-12-30T06:13Z checked: The plan's list of secrets holds: a marker typed or shown is in nothing that the voice was told and in no log line, at the lock the length of a password neither
- 2026-12-30T06:15Z Built and green at 6dde90a7cb: kit run 52685513222 and desktop run 52689106896, each of 16 faults put back seen red. Both outside readers are reading it now.
  - It lands together with the base's half (T2712) or after it.
- 2026-12-30T06:28Z Both outside readings are done. One list of repairs is with the agent; the first is that keeping the reader's setting never stands in the way of a password check. It lands after that, with or after T2712.
- 2026-12-30T07:02Z The repairs from the reading are written and pushed (1b51c5ee54), the reader's word now as T2712's account service takes it, with its example lines in the check. Hosted jobs are running.
- 2026-12-30T07:02Z Our half and the base's use the same lines now, checked against the base's examples. The two together, on a real sign-in, are tried in image 33.
- 2026-12-30T09:13Z Taking over (a second agent). The last plain hosted check failed one unit test: it still asked sign-in's connection to give up after its limit, which the last change ended on purpose. The test now tries the session's connection. The fault run passed, but two of its faults were only red on this same stale test, so they are run again.
- 2026-12-30T09:17Z Joined with T2710 and the 80th build on kit/reader-82. The join needed one repair beyond the conflicts: sign-in's kept 'on' ran before the keys were the compositor's, so its voice would not have started. Targeted checks are running on both processors.
- 2026-12-30T09:53Z Targeted checks on the joined tree are green on both processors (unit 793, clippy, the lock, voice, reader and speech steps). One expectation changed: the reader coming on is now said in the screen's language. The one full kit and desktop run, both processors, is started.
- 2026-12-30T10:04Z Correction to the last but one line: the wrong order at the join would not have kept the voice from starting, only put its start off until the first sentence. A check for it is being run.
- 2026-12-30T10:48Z Full runs on kit/reader-82 at 57d414396d, both processors.
  - Kit 52725094936: every job passed, macOS too.
  - Desktop 52725090478: every job passed after one rerun of x86_64 compositor part 5, which failed once on an app-menu step.
  - The head a5a56a4b37 adds one check only, run alone on arm64 (gh-52727056780): green, and red with the wrong order put back.
  - The material for the two outside readings is written and not sent.
- 2026-12-30T10:50Z Joined with T2710 on kit/reader-82 (a5a56a4b37); the full kit and desktop runs are green on both processors. The outside readings have begun. For Build 82.
- 2026-12-30T13:52Z Same head for this task: ea402944d3 on kit/reader-82, hosted arm64 checks pass.
- 2026-12-30T13:55Z The round of ten repairs is in, kit/reader-82 at ea402944d3. Hosted arm64: 800 unit tests, clippy and six steps green; with each old behaviour put back, its own check goes red (one of the ten has no such check). Next: the coordinator reads the round, then it joins desktop 82.
- 2026-12-30T13:56Z The coordinator has read the round of repairs: accepted for desktop 82.
- 2026-12-30T19:20Z Joined into the branch of the desktop's 82nd build (41f3ef31ac).
- 2026-12-30T23:24Z What is built of this is on main with the desktop's 82nd build (3fe5ae3bbe), checked on both processors. It reaches a computer with the image that takes this build, which OS decides. Open for the points left under "Done when".
