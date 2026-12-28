---
id: T1888
title: Image tests: a crash of our programs leaves its stack
status: done
owner: os-coordinator
area: os
created: 2026-12-27
updated: 2026-12-27T10:59Z
parent: T1887
---

## Goal

When one of our programs crashes in an image test, the test's report says where.

Today the report has the signal and the program's last lines, but no stack: the crash of T1887 could not be read further. Kit asked for it on 2026-12-27.

Only the test machines change. What an app of a person's leaves behind when it crashes stays as it is.

## Done when

- [x] A program of ours that is made to crash in the desktop's test (G7) leaves its stack in the report, or its dump as a file beside it, with the build id of each module of ours
- [x] It is written where the unstripped modules of an image are, found by build id
- [x] A run without a crash is no slower

## Log

- 2026-12-27T01:15Z started
- 2026-12-27T01:15Z Started on base/test-stacks: reading why no stack is kept today.
- 2026-12-27T01:20Z Code on base/test-stacks: G7's machine reports each crashed program's stack and build ids, cores of our apps and shell pieces beside the results. A trial run with two forced crashes is pushed.
- 2026-12-27T02:49Z Trial run 52037279472: a crashed Node app leaves its core beside the results (4 MB); one Node app got neither stack nor core, and Node got no stack. Cause not known. Diagnostics and the G7 check are on the branch, not yet run. Trial commit taken out.
- 2026-12-27T02:58Z On a real computer a crash of an app of ours leaves its whole stack: tried on the test PC with Files, and with Node alone.
  - In the tests' desktop machine the core does not fit into its small disk in memory, so the stack or the core is missing there. The tests get room for it.
  - Added: the last step of that test makes one app crash and checks that its stack and core are there.
  - Asked of Kit: to keep the names of the framework's module apart when it is built, so that its frames can be read.
- 2026-12-27T03:00Z Second round pushed (run 52047717443): cores written to the disk in G7's machine, G7 aborts Files last and checks stack and core, /usr/libexec/rouge-* watched, module's names kept apart (Kit agreed).
- 2026-12-27T04:03Z Run 52047717443: the cores' folder was wrong (1 MiB), so no core; the start crash of T1887 happened in G7 again. The module in the image grew by 1.8 MB; two builds give the same artifact (52047827671). Both fixes are committed on the branch, not pushed or run.
- 2026-12-27T04:05Z The report now has the kernel's own fault lines. Pushed without a run; the two-builds check of the module is started, then a merge of main and one image run.
- 2026-12-27T04:45Z Two builds of the module with the fix give the same artifact (52054458416, 3916 files). Size and names are checked from the image run, which waits for main's image jobs.
- 2026-12-27T05:24Z Main merged into the branch and the one image run is pushed (52062308430, image and the play group).
- 2026-12-27T06:27Z Image run 52062308430 is green: G7 keeps its own made crash whole (stack through node and our module, core beside the results). Starting the play group again five times on that image, three first.
- 2026-12-27T06:53Z Merged base/joint-10 into the branch (5938a0b30, not pushed). rouge-power's aborts read from their cores: it panics when its log line meets a closed pipe. Three play repeats on the old image: Tasks did not crash.
- 2026-12-27T06:53Z The new check found a real fault at once: in two of four runs the power service was cut off, because nobody read its log any more once the desktop had ended. Its saved memory named the cause. The repair goes with this branch; the other programs of ours have T-number of their own.
- 2026-12-27T06:53Z The task for the other programs is T1988.
- 2026-12-27T06:54Z rouge-power: a log line into a closed pipe is now dropped, with a test (own commit after the merge, not pushed). The test is not yet compiled or run.
- 2026-12-27T07:02Z In the tenth joint branch (1b3937a52), whose full run 52072405472 has begun. It lands on main when that run is read and green.
- 2026-12-27T07:02Z The power service is repaired: a log line that nobody reads is dropped. Its new test fails with the old behaviour and passes with the repair; all 47 tests of the service pass.
- 2026-12-27T08:51Z blocked: Lands on main with the tenth joint branch, whose last five test parts are running (52081250835).
- 2026-12-27T08:56Z checked: A program of ours that is made to crash in the desktop's test (G7) leaves its stack in the report, or its dump as a file beside it, with the build id of each module of ours
- 2026-12-27T08:56Z checked: It is written where the unstripped modules of an image are, found by build id
- 2026-12-27T08:56Z blocked: On main; the joint run kept the memory of the crash that the test makes. Left: the length of a run without a crash, read from main's own run (52084267186).
- 2026-12-27T10:59Z The length of a run without a crash, in the graphics group, the same eight tests each time: 493 s on main with the change (52084267186), 480 and 483 s before (52030909826, 52018387428). The sealing step, which the change does not touch, went from 112 to 123 s between the same runs, so 10 s is what the runners vary by.
  - The play group, where the test makes its crash, took 1061 s as a job, against 1031 and 1116.
- 2026-12-27T10:59Z checked: A run without a crash is no slower
- 2026-12-27T10:59Z unblocked
- 2026-12-27T10:59Z done

## Result

On main since the tenth landing. A crash of one of our programs in the desktop's tests leaves its stack in the report, or its memory as a file beside it, with the build id of each module; a run without a crash takes no measurable time more.
