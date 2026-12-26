---
id: T1752
title: Framework: a window that comes and goes left 13 KB behind, once
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-26T18:32Z
---

## Goal

In main's whole run of 2026-12-26 (51986543703, x86_64) an app that opened and closed 120 windows, one after the other, had 12.8 KB more in use for each. The check allows 10 KB.

Nine other readings on both processor types lie between -1.9 and 3.4 KB. So it is one jump, or something that is kept only sometimes.

## Done when

- [ ] It is known whether memory grows with each window, or jumps once
- [ ] What is kept is let go, or the check reads so that one jump is not taken for a leak

## Log

- 2026-12-26T18:32Z Two trials run, one on each processor type: twelve times 550 windows, read at every fortieth. A jump shows as one step, a leak as a slope.
