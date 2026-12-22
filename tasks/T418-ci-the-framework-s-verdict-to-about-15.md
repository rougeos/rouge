---
id: T418
title: CI: the framework's verdict to about 15 minutes
status: in-progress
owner: performance agent
area: kit
created: 2026-12-22
updated: 2026-12-22T04:45Z
---

## Goal

The framework workflow's verdict goes from about 18 minutes to about 15.5.

From the weekly performance review (T389), four cuts that only move the verdict together, because the four test jobs are even:
- our crates are compiled twice in the build (the module, then the scroll trace tool): once, or in a job beside the build, saves 1.2 minutes of every run;
- the prototypes' pictures are 7.5 of the pictures job's 12.3 minutes and grow with every design round: take them at one scale;
- the clean-install check draws all 291 entries twice to prove that they load: load them, and draw one a file;
- move one part from the first behaviour shard to the third.

The tested module must stay the shipped one, and nothing that is checked today stops being checked: each cut says what fault would now be seen later, and where.

## Done when

- [ ] The verdict's time on three runs after the change against three before, read from the runs; the tables in kit/docs/ci.md hold the new figures (they have drifted: pictures 12.3 minutes where the table says 4 to 6, conformance 12.8 where it says 9 to 10).
- [ ] For each cut, what is no longer drawn or run and which other check still covers it.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-22T04:45Z started
