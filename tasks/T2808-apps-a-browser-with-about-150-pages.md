---
id: T2808
title: Apps: a browser with about 150 pages reaches our limit of processes
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-30
updated: 2026-12-31T07:23Z
parent: T2780
---

## Goal

A browser with many pages open does not stop at our own limit.

Measured on the test PC on 2026-12-30: with about 146 pages open, each in a process of its own, a browser reached the 4,096 processes and threads an app may have. Every page opened after that failed at once, with memory and swap still free. The figure was chosen and not measured, as its file says.

With compressed memory only, another end came first: at 144 open the system's memory watcher ended all of the browser's pages together, not one of them.

## Done when

- [x] The limit for an app is measured and raised, and a fork bomb in an app still stops at it while the session can start programs
- [ ] It holds on a computer with 8 GB of memory and on one with 4 GB
- [x] It is decided what the memory watcher ends first when a browser fills the memory: one page, or all of them

## Log

- 2026-12-30T20:35Z started
- 2026-12-30T20:53Z Limit set to 20% of the system's tasks per app (about 6,200 on 4 GiB, 12,000 on 8 GB), on branch base/app-tasks at 7007848323. In a hosted VM, M1's new judgement fails with the old 4,096 and passes with 20%. Not tried with a real browser yet; what the memory watcher ends first is written up for a decision.
- 2026-12-30T20:53Z Coordinator: the new limit is read and accepted for image 34 (c242445533, 7007848323): an app may have a fifth of the system's processes and threads, about 12,000 on 8 GB, where 400 browser pages need about 10,800.
  - What ends first when memory is full stays as it is: the guard pauses and asks, systemd-oomd stands behind it, since it alone acts when the guard fails.
  - Whether a browser can lose single pages instead of all needs one measurement with a real browser; it is taken along with the next run on the test PC (T2780).
- 2026-12-30T20:54Z checked: It is decided what the memory watcher ends first when a browser fills the memory: one page, or all of them
- 2026-12-31T04:20Z Coordinator: on main with image 34 (7ce0fed8bb). main's own full run is going (52900441777); it is closed when that is green and what is left on its list is seen.
- 2026-12-31T07:23Z Tried with a real browser on the test PC (32 GB, image 34): 400 pages open at once in one browser, each in a process of its own.
  - 4,847 processes and threads, over the old limit of 4,096 and far under the new one of 50,806 on that computer; 3.8 GB of memory in all; nothing refused, nothing ended.
  - They were small test pages, about 12 threads each; the first measurement had 28 a page. Left: the same on a computer with 8 GB.
- 2026-12-31T07:23Z checked: The limit for an app is measured and raised, and a fork bomb in an app still stops at it while the session can start programs
