---
id: T2583
title: Tests: each part of the updates test is described in one place
status: done
owner: updates-table
area: os
created: 2026-12-29
updated: 2026-12-29T18:12Z
---

## Goal

The parts of the updates test, and what each one is started with, stand in one table that the workflow asks. T1498 did the same for the accounts test.

Today a part is written in many places. The workflow alone has two lists of 19 and 18 parts, and changes to it met in conflict 6 times since 2026-12-28 (the weekly review, T1389).

## Done when

- [x] The parts and their arguments are the same before and after, for each kind of run
- [x] A part without a row, or a row without a part, fails the check of the sources, seen red
- [x] One run of the updates test is green with it

## Log

- 2026-12-29T10:39Z started
- 2026-12-29T10:52Z One table of the parts is written and committed locally; every kind of run starts the same jobs with the same arguments as before. Planted faults fail the check of the sources.
- 2026-12-29T10:52Z checked: A part without a row, or a row without a part, fails the check of the sources, seen red
- 2026-12-29T10:52Z checked: The parts and their arguments are the same before and after, for each kind of run
- 2026-12-29T10:56Z The table is written and read: 104 kinds of run give the same jobs, arguments and wanted tests as before. Three parts now run with it, on image 25's build.
- 2026-12-29T11:15Z checked: One run of the updates test is green with it
- 2026-12-29T11:15Z Three parts of the updates test ran with the table on image 25's build, and all passed, the verdict too. It goes to main with image 27.
- 2026-12-29T12:55Z Its work is in image 27, whose full run is building now. No agent is at work on it until that run is read.
- 2026-12-29T14:35Z In image 27, whose tests are nearly through. It closes when that image is on main.
- 2026-12-29T15:39Z Built and in image 28, whose full run is going. It closes when that image is on main.
- 2026-12-29T17:19Z Finished and in image 28, whose second full run is in its tests. It closes when that image is on main.
- 2026-12-29T18:12Z On main with images 27 and 28 (5388602ded), after a green full run on both architectures.
- 2026-12-29T18:12Z done
