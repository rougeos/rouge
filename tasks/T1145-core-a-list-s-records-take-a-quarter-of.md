---
id: T1145
title: Core: a list's records take a quarter of the memory
status: done
owner: t102-quick-look
area: kit
created: 2026-12-24
updated: 2026-12-24T05:05Z
parent: T1100
---

## Goal

A list hands its rows to the framework as records. Each is held today with its field names written out again: a file's record is 235 bytes as text and 3.4 KB as held.

In Files with 3,000 files that is 9.9 MB, and 2.8 MB in a closer form. It grows with the folder: about 28 MB at 12,000 files, if it grows evenly.

The design is in kit/docs/proposals/kept-props.md (T1100), change 1. T1100's own change, equal class lists held once, comes after this one, as it can use the same form.

It starts when T650's round does not need its owner. The renderer's fork is not touched.

## Done when

- [x] A list's records are held in the closer form: values in a row, the names once for all records with the same ones; a record whose fields differ has a shape of its own
- [x] Files with 3,000 files holds at least 6 MB less, counted, and its private memory is measured before and after on both architectures
- [x] By turns against main: the first frame of a list, a scroll through 1,200 rows and a change to every row are no slower, and the records of 3,000 files are read in no more than today's 7 ms
- [x] A check that fails when a binding reads a field from the wrong place, seen to fail; conformance, lists and tables green on both architectures

## Log

- 2026-12-24T01:14Z started
- 2026-12-24T01:16Z The form is written on the branch kit/t1145-records (cut from T566's): a record is its values in a row and a pointer to its names, which all records with the same names share.
  - The wire and the reconciler do not change. A name is found by a binary search in the sorted names, not by a place remembered per binding: simpler, and the speed check will say if it is enough.
  - Compiling and the core's tests run on a hosted runner, with a fault (each name read one place on). The measure by turns against T566's head is written on a trial branch that never lands.
- 2026-12-24T01:23Z The branch is kit/t1145-landing now, cut from the joint tree the coordinator named (cce66ee2b), which holds T566 as one commit. kit/t1145-records is left behind and is not to be read.
- 2026-12-24T01:26Z The first draft compiles and the core's tests pass on arm64 (gh-51480753504, on the earlier base). With a fault, each name read one place on, 11 tests fail: the new one of the records and ten older ones.
  - The same on the clean branch runs on x86_64 (gh-51482003550). Before against after, by turns, runs on both architectures (gh-51482289309, gh-51482327398): reading 3,000 files' records, filling every row, a list's first frame, its scroll, a change to every row, and private memory of Files and Tasks.
- 2026-12-24T01:29Z On the clean branch the core's tests pass on x86_64 too, and the same fault fails 11 tests (gh-51482003550).
  - That run also showed that the tests of backend-rune do not compile in the joint tree: a new test of T760 uses a prop that T566 moved. Not from this change; told to the coordinator with the mend.
- 2026-12-24T01:31Z The joint tree's test mend is in the branch (124399715). The unit tests of the core and of backend-rune, then 22 parts of the behaviour checks that work lists and tables, run on both architectures (gh-51483112684, gh-51483140653).
- 2026-12-24T01:52Z First measure on arm64 (gh-51482289309), of the first draft: less memory as planned, but slower, so it does not stand.
  - Records held: Messages 0.75 to 0.33 MB, Tasks 0.30 to 0.09 MB.
  - Read: Messages' 616 records 0.95 to 1.40 ms, Tasks' 76 records 0.96 to 1.10 ms.
  - A row of Tasks filled: 3.5 to 4.3 us; of Messages the same as before.
  - Files did not start in the measure, for want of its data folder; that is mended in the trial.
  - Cause: each record was read as a JSON object first and rewritten, and each field was copied to be looked at.
  - Changed: a batch's records are read straight into the kept form, and an expression points into the record. The first draft's jobs of lists and tables are stopped, as they judged code that is gone.
- 2026-12-24T02:02Z The second form (3198b3835): the unit tests of the core and of backend-rune pass on x86_64 (gh-51486455834). With each name read one place on, 14 of them fail.
  - Running on both architectures: before against after by turns (gh-51487686031 arm64, gh-51487699266 x86_64), and 22 parts of lists and tables (gh-51487711909 arm64, gh-51487725428 x86_64).
- 2026-12-24T02:27Z The second form measured by turns, six rounds (gh-51487686031 arm64, gh-51487699266 x86_64). Files' 3,002 records, before and after:
  - Held: 10.38 to 2.28 MB, on both.
  - Read: 7.1 to 4.7 ms on arm64, 5.7 to 3.8 ms on x86_64. A row filled: 2.56 to 2.22 us, 2.05 to 1.80 us.
  - Private memory of Files, open: 61.9 to 53.7 MB, 61.0 to 53.5 MB. Tasks: about the same.
  - A list of 1,200 rows, all changed: the batch is applied in 0.8 ms where it took 2.3 to 2.5. Its scroll is the same.
  - Not good yet: on arm64 a window of 3,000 plain elements is slower (a change to all applied in 2.44 ms for 2.24, the first showing in 7.70 for 7.15, its drawing about 5 percent). Not seen on x86_64.
  - Likely cause, not shown yet: the new decoder freed each op as it went. It keeps the batch whole again, and the measure runs again with ten rounds (gh-51491633971, gh-51491646643).
- 2026-12-24T02:35Z The 22 parts of lists and tables pass on arm64 with the second form (gh-51487711909, 3198b3835): 613 checks. Two are not judged there, as they need the compositor (lifetime.ours, patches.layer-only); the full run has it.
  - The job reads as failed only because its script ends with a search for failures that finds none.
- 2026-12-24T02:35Z Correction: the 22 parts hold 594 checks, not the 613 of the entry before this one. All 594 passed.
- 2026-12-24T02:40Z The 22 parts of lists and tables pass on x86_64 too (gh-51487725428, 3198b3835): 594 checks, the same two not judged for want of the compositor.
  - The mend for plain elements on arm64 is pushed (872a8def5). Its unit tests run on arm64 (gh-51493601481); its measure is still running.
- 2026-12-24T02:52Z With the mend (872a8def5) the unit tests of the core and of backend-rune pass on arm64: 607 (gh-51493601481). With each name read one place on, 14 fail, as before.
  - The measure of the mend still runs on both architectures.
- 2026-12-24T03:01Z checked: A list's records are held in the closer form: values in a row, the names once for all records with the same ones; a record whose fields differ has a shape of its own
- 2026-12-24T03:01Z checked: Files with 3,000 files holds at least 6 MB less, counted, and its private memory is measured before and after on both architectures
- 2026-12-24T03:01Z checked: By turns against main: the first frame of a list, a scroll through 1,200 rows and a change to every row are no slower, and the records of 3,000 files are read in no more than today's 7 ms
- 2026-12-24T03:01Z The mend holds, by turns, ten rounds (gh-51491633971 arm64, gh-51491646643 x86_64). Plain elements on arm64 are back: a change to 3,000 applied in 2.30 ms for 2.28, drawn in 35.1 for 35.4. So the cause was the batch freed op by op.
  - The records of 3,000 files: 10.4 to 2.3 MB held; read in 4.8 ms for 8.0 (arm64), 3.0 for 4.9 (x86_64).
  - Private memory of Files: 61.8 to 54.9 MB (arm64), 60.8 to 53.3 MB (x86_64). Tasks: 0.5 to 2 MB less.
  - A list's first frame, its scroll and a change to every row: no slower on either; the change's batch is applied in about a third of the time.
  - The documents have the figures. Head: 11b7e8393 of kit/t1145-landing. Clippy runs on it (gh-51496667229).
- 2026-12-24T03:04Z Ready for the coordinator's reading: 11b7e8393 of kit/t1145-landing. Clippy names nothing in the changed files (gh-51496667229).
  - Left for the full run: conformance, the other parts, and the two checks that need the compositor. The lists' and tables' parts ran on the code before the last mend.
- 2026-12-24T03:27Z Read and accepted by the coordinator: it is in the seventh joint tree (kit/joint-g1) and waits for that tree's full run and landing.
- 2026-12-24T03:53Z blocked: finished; waits for the seventh joint tree's full run and landing
- 2026-12-24T05:05Z checked: A check that fails when a binding reads a field from the wrong place, seen to fail; conformance, lists and tables green on both architectures
- 2026-12-24T05:05Z done

## Result

On main in 8cf15e7dc: 3,002 files take 2.3 MB of records instead of 10.4; kit run 51506102329 and desktop run 51506106486, read job by job (Linux on both processors, macOS).
