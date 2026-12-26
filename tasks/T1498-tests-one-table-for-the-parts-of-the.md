---
id: T1498
title: Tests: one table for the parts of the accounts test
status: done
owner: os-coordinator
area: os
created: 2026-12-24
updated: 2026-12-24T23:12Z
parent: T1389
---

## Goal

A part of the accounts test is described once, in accounts.py: its short job, whether it writes a stress line, and its test IDs. accounts.yml asks for the matrix, the arguments and the verdict's wanted list instead of holding six copies.

When: after the open branches that touch accounts.py or accounts.yml have landed.

## Done when

- [x] For short mode, full mode and each single value of `parts`, the matrix, arguments and wanted list printed before and after are the same, except where the old verdict was wrong, and each such difference is listed.
- [x] A hand run with `parts=["SV"]` ends with a verdict that judges SV (today, by reading, it reports the part as missing).
- [x] A part without a row, or a row without a part, fails in `lint (sources)`.
- [x] os/README.md, "A part of the accounts test", says the one place.

## Log

- 2026-12-24T20:39Z started
- 2026-12-24T20:46Z Step 1 committed on base/checks-short: one table in accounts.py (TABLE).
  - accounts.yml asks it for the jobs, their arguments and the verdict's wanted list; 'accounts.py check' runs in lint (sources).
  - Compared with the old workflow's own shell text: same arguments except the CT job's order (GB before HC); the wanted list only grows.
  - Old verdict was wrong for: a hand run of SV, FP, AD or short-1 to short-3 (asked for a stress line that none writes); HC or TR alone (asked for nothing).
  - Newly required in every run: the IDs of O, FP, F4, AD and SV (37 wanted names before, 101 after, short mode).
- 2026-12-24T20:49Z checked: For short mode, full mode and each single value of `parts`, the matrix, arguments and wanted list printed before and after are the same, except where the old verdict was wrong, and each such difference is listed.
- 2026-12-24T20:49Z checked: A hand run with `parts=["SV"]` ends with a verdict that judges SV (today, by reading, it reports the part as missing).
- 2026-12-24T20:49Z checked: A part without a row, or a row without a part, fails in `lint (sources)`.
- 2026-12-24T20:49Z checked: os/README.md, "A part of the accounts test", says the one place.
- 2026-12-24T23:12Z done

## Result

The parts of the accounts test stand in one table that the workflow asks; a part without a row, or a row without a part, stops the run in its first minute. On main with T1491.
