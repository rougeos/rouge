---
id: T1838
title: Settings — Keep Large Files accurate when a later batch repeats a row
status: queued
owner: Settings storage agent
area: apps
created: 2026-12-26
updated: 2026-12-26T23:17Z
parent: T802
---

## Goal

The earlier shortlist comparison kept the first row for each ID. The revised report in T1822 discards all rows with a repeated ID and marks the reading partial. Check what this means when Settings shows only the largest few files.

Use generated report rows in memory and compare with the full report at 10fc45b07. This is a report calculation only. No folder scans, account data, services or preview changes.

## Done when

- [ ] Include a top row repeated in the last batch, repeats outside the shortlist, invalid sizes, ties across batches, and partial or canceled readings. Compare the leading rows, omitted rows and coverage with the full report.
- [ ] Give a private example that matches the revised report, with a clear count of the rows and IDs it must keep. State the cost of refilling a vacated place and whether a single bounded pass can establish a whole result.
