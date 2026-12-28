---
id: T1988
title: Our services: a log line that nobody reads never ends a program
status: done
owner: os-coordinator
area: os
created: 2026-12-27
updated: 2026-12-28T01:45Z
parent: T1888
---

## Goal

A program of ours goes on when nobody reads its log.

Found on 2026-12-27 by the new crash check (T1888): the power service was cut off in two of four test runs. The desktop, which reads its log lines, had ended. The next line could not be written, and our Rust programs are built so that this ends them on the spot.

The power service is repaired with T1888. The same is in twelve more programs, the account service among them. There the system keeps the log open, so it is rare; but a log line must never be able to end a program in the middle of its work.

## Done when

- [x] Each of our programs that is built to stop at an internal error drops a line it cannot write, and goes on
- [x] A test for the account service and the apps service: their log's reader goes away in the middle of a change, and the change is finished
- [x] A check refuses a new program of ours without it

## Log

- 2026-12-27T14:08Z started
- 2026-12-27T14:08Z All programs' print lines now drop what they cannot write, and the lint refuses a new one (red first: 421 lines). accounts/src/own.rs waits for two branches that change it. No test yet with a real reader going away in the account or apps service. A full run is under way.
- 2026-12-27T14:37Z The image run is red: one program does not compile after the change (the new line stands above the file's opening comment). Being repaired, and every program the change touches is built before the next push.
- 2026-12-27T15:02Z First run red: the macro stood above two files' own documentation (power-modes, audio-dsp). Repaired and pushed. Built with cargo check --all-targets in the build machine: peer, accounts (also with test-hook), memory-guard, picture-helper, apps, answers, audio-dsp, example, idle-guard, leave, network, power, power-modes, secrets, x11. All pass.
- 2026-12-27T16:12Z Full run 52126695458 read: everything green but accounts short-5, where S-C-died's five tries never caught a shrink under way, so nothing was tried (T178's). accounts/src/own.rs's lines still wait; the coordinator takes its exemption out in the thirteenth joint branch. Not done: a test with a log's reader really gone in the account or apps service.
- 2026-12-27T17:52Z blocked: Built and accepted; waits for the thirteenth joint branch (run 52138384319) to land.
- 2026-12-27T18:37Z checked: Each of our programs that is built to stop at an internal error drops a line it cannot write, and goes on
- 2026-12-27T18:37Z checked: A check refuses a new program of ours without it
- 2026-12-27T18:37Z unblocked
- 2026-12-27T18:37Z Lands with the thirteenth joint branch. Its full run, 52138384319, is green: 63 jobs, 407 tests, 402 passed and 5 that only record. The account service's own lines are changed too. Left: the test with a log's reader really gone, in the account service and in the apps service.
- 2026-12-27T18:53Z Item 2: a test each for the account service and the apps service, branch base/log-reader-gone (033d46b1b). Green and red seen in the build machine; runs under way.
  - Account service: the real program, built as the image builds it; with the old print line it ended with SIGABRT in the middle of the change.
  - Apps service: the service's code in a process of its own (the service answers only a caller of a person's session); with the old print line the process ended.
  - The log is a stream socket in both, as the journal's is.
- 2026-12-27T19:51Z Item 2 is ready for the coordinator: base/log-reader-gone, head 033d46b1b.
  - Runs: base 52155458451 green ([image]; both elements were built, so their cargo tests ran), accounts-root 52155401192 green (the new root test ran and passed, on 757d22854; the later commit changes only the apps test).
- 2026-12-27T19:52Z checked: A test for the account service and the apps service: their log's reader goes away in the middle of a change, and the change is finished
- 2026-12-27T19:52Z Read and accepted: base/log-reader-gone at 033d46b1b, two tests and the step that builds the program they need. With the old way of writing a log line both fail; with ours the change is finished and the service still answers.
- 2026-12-27T19:52Z blocked: Accepted. Lands with the fifteenth joint branch.
- 2026-12-28T01:45Z done

## Result

On main with the fifteenth joint branch, after a full run.
