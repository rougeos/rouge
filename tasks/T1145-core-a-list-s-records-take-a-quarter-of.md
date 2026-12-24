---
id: T1145
title: Core: a list's records take a quarter of the memory
status: in-progress
owner: t102-quick-look
area: kit
created: 2026-12-24
updated: 2026-12-24T01:26Z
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
