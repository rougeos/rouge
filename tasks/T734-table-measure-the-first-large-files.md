---
id: T734
title: Table — Measure the first large Files listing and repeated row preparation
status: in-progress
owner: t642-table-pictures
area: kit
created: 2026-12-23
updated: 2026-12-23T10:47Z
parent: T728
---

## Goal

Files uses stable columns and row keys. On the headless arm64 host in T728 the first 12,000-row listing prepared Table records 23 times across eight cold starts. Extra passes cost a median 8.5 ms of thread CPU. After the first pass a median 292 ms remained before presentation feedback, including scheduling and buffering.

Table slices columns on each render and that value is a dependency of the records memo. The memo also reads pictureOf, so merely stabilizing columns could suppress an image update. Measure the path before changing it.

## Done when

- [ ] Compare a small listing and 12,000 entries with the Files columns and stable row keys. Distinguish repeated JS preparation from submission, rendering, scheduling and first presentation where possible.
- [ ] Measure the effect of a targeted change, or explain why the extra passes are necessary. Preserve selection, cursor, focus, and a new picture on an unchanged row. Share the result with Apps.

## Log

- 2026-12-23T10:46Z assigned: t642-table-pictures
- 2026-12-23T10:47Z started
- 2026-12-23T10:47Z Started. Branch kit/t734-table-records, cut from main at 68707017a. First the measuring: the record preparation apart from submission, layout and first presentation, on 2 and 12,000 rows; no change to the table before the figures are sent.
