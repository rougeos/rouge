---
id: T1498
title: Tests: one table for the parts of the accounts test
status: queued
owner: os-coordinator
area: os
created: 2026-12-24
updated: 2026-12-24T20:27Z
parent: T1389
---

## Goal

A part of the accounts test is described once, in accounts.py: its short job, whether it writes a stress line, and its test IDs. accounts.yml asks for the matrix, the arguments and the verdict's wanted list instead of holding six copies.

When: after the open branches that touch accounts.py or accounts.yml have landed.

## Done when

- [ ] For short mode, full mode and each single value of `parts`, the matrix, arguments and wanted list printed before and after are the same, except where the old verdict was wrong, and each such difference is listed.
- [ ] A hand run with `parts=["SV"]` ends with a verdict that judges SV (today, by reading, it reports the part as missing).
- [ ] A part without a row, or a row without a part, fails in `lint (sources)`.
- [ ] os/README.md, "A part of the accounts test", says the one place.
