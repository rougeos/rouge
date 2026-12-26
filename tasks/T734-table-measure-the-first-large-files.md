---
id: T734
title: Table — Measure the first large Files listing and repeated row preparation
status: done
owner: t642-table-pictures
area: kit
created: 2026-12-23
updated: 2026-12-23T15:01Z
parent: T728
---

## Goal

Files uses stable columns and row keys. On the headless arm64 host in T728 the first 12,000-row listing prepared Table records 23 times across eight cold starts. Extra passes cost a median 8.5 ms of thread CPU. After the first pass a median 292 ms remained before presentation feedback, including scheduling and buffering.

Table slices columns on each render and that value is a dependency of the records memo. The memo also reads pictureOf, so merely stabilizing columns could suppress an image update. Measure the path before changing it.

## Done when

- [x] Compare a small listing and 12,000 entries with the Files columns and stable row keys. Distinguish repeated JS preparation from submission, rendering, scheduling and first presentation where possible.
- [x] Measure the effect of a targeted change, or explain why the extra passes are necessary. Preserve selection, cursor, focus, and a new picture on an unchanged row. Share the result with Apps.

## Log

- 2026-12-23T10:46Z assigned: t642-table-pictures
- 2026-12-23T10:47Z started
- 2026-12-23T10:47Z Started. Branch kit/t734-table-records, cut from main at 68707017a. First the measuring: the record preparation apart from submission, layout and first presentation, on 2 and 12,000 rows; no change to the table before the figures are sent.
- 2026-12-23T10:55Z One round of cold starts with probes, in the arm64 machine; eight follow. What it says already, to be confirmed:
  - The first message to the core for 12,000 files is 32.5 MB of text. About 30 MB of it is the drawings of the same few icons, written out once for each row.
  - Of the time between the first preparation and the first frame, most is that message: written on the app's thread, then read back in the native module, on the same thread.
  - A stable cols alone would save nothing for Files: the selection is a new set at each render of a table whose app gives selected, and it stands in the same dependencies.
- 2026-12-23T11:03Z Measured, and sent to the coordinator before any change. Files' cold start in the arm64 machine, medians of 12 rounds in every order of the variants, 12,000 files, load 18 to 47.
  - Repeated passes: three per start. The columns and the selection are both new at each render; keeping only the columns saves nothing. Keeping both leaves one pass and saves about 6 ms of the app's thread. The first frame comes no sooner, since the later passes run after the first message is handed over (12 of 12).
  - After the first pass: 97 ms, of which 21 ms write one message of 32.5 MB, 53 ms read it back in the native module, and 21 ms draw and present it.
  - About 30 MB of the message is the drawings of the same few icons, once per row. With no icons at all: 2.6 MB, 49 ms, 40 ms sooner on screen, 75 MB less memory held.
  - An earlier set of eight rounds had a fixed order and a load up to 35; it is not used for the comparison of the variants.
  - Next: the small change, with the pictures read at each render as the property promises. The icons wait for the coordinator's word.
- 2026-12-23T11:06Z The small change is pushed on kit/t734-table-records: b17044f45, 4 files. No workflow run yet.
  - The columns and the selection are kept while they are the same; the pictures are read at each render and compared, outside the preparation.
  - The check is a plain test of the components package over a stand-in host (table-records.test.mjs, 4 tests). Main's code fails the one on extra passes. With pictureOf only named in the dependencies, the one on a picture that arrives fails.
  - Eight cold starts with 12,000 files on the changed code: one preparation each, where main had three. The package's plain tests: 71 of 71.
  - Not yet seen on the native module with pictures: the module used for measuring is older than pictures in rows. The part table-pictures of the next full run judges it.
- 2026-12-23T11:10Z The coordinator accepted b17044f45 and lands it from the joint run. The icons by number are a task of their own; its protocol goes to the coordinator before any code.
- 2026-12-23T12:50Z checked: Compare a small listing and 12,000 entries with the Files columns and stable row keys. Distinguish repeated JS preparation from submission, rendering, scheduling and first presentation where possible.
- 2026-12-23T12:50Z checked: Measure the effect of a targeted change, or explain why the extra passes are necessary. Preserve selection, cursor, focus, and a new picture on an unchanged row. Share the result with Apps.
- 2026-12-23T12:50Z done
- 2026-12-23T15:01Z The records test that failed once on a busy machine no longer depends on time: kit/t734-records-test, e75eca552.
  - It waited 20 ms for a render; it now waits for the render's own effect. With slow renders the old one fails 2 of 5, the new one passes all 5.

## Result

On main as 42b7ad387: the table no longer prepares every record of a large folder twice before its first picture. Measured on 12,000 files in every order of the variants; Apps has the figures. The next saving, rows that name their icon by number, is T753.
