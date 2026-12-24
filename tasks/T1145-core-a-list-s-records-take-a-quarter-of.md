---
id: T1145
title: Core: a list's records take a quarter of the memory
status: in-progress
owner: t102-quick-look
area: kit
created: 2026-12-24
updated: 2026-12-24T01:52Z
parent: T1100
---

## Goal

A list hands its rows to the framework as records. Each is held today with its field names written out again: a file's record is 235 bytes as text and 3.4 KB as held.

In Files with 3,000 files that is 9.9 MB, and 2.8 MB in a closer form. It grows with the folder: about 28 MB at 12,000 files, if it grows evenly.

The design is in kit/docs/proposals/kept-props.md (T1100), change 1. T1100's own change, equal class lists held once, comes after this one, as it can use the same form.

It starts when T650's round does not need its owner. The renderer's fork is not touched.

## Done when

- [ ] A list's records are held in the closer form: values in a row, the names once for all records with the same ones; a record whose fields differ has a shape of its own
- [ ] Files with 3,000 files holds at least 6 MB less, counted, and its private memory is measured before and after on both architectures
- [ ] By turns against main: the first frame of a list, a scroll through 1,200 rows and a change to every row are no slower, and the records of 3,000 files are read in no more than today's 7 ms
- [ ] A check that fails when a binding reads a field from the wrong place, seen to fail; conformance, lists and tables green on both architectures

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
