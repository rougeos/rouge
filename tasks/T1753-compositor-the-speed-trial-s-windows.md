---
id: T1753
title: Compositor: the speed trial's windows draw on the graphics card, as apps do
status: in-progress
owner: t1729-handovers
area: kit
created: 2026-12-26
updated: 2026-12-26T21:29Z
parent: T1729
---

## Goal

The trial of the desktop's drawing speed on a real machine opens windows of its own. They hand over their pictures in ordinary memory, and the compositor copies each one as it draws.

Our apps, and most others, draw on the graphics card and hand over a buffer there: nothing is copied. So at 5120x2880 the trial's six windows measure the copying, and say little of the goal of 120 pictures a second there.

Found with T1729's reading.

## Done when

- [ ] The trial's windows can hand over buffers made on the card, and the report says which kind was used
- [ ] Read on both real machines at 2560x1600 and at 5120x2880, with and without a blur

## Log

- 2026-12-26T20:34Z assigned: t1729-handovers
- 2026-12-26T20:34Z started
- 2026-12-26T20:35Z plan: the trial's window client draws into GBM buffers offered by linux-dmabuf feedback, the old shared-memory kind stays as a choice; scenes at two sizes with and without a blur, plus unchanged windows; long pictures described one by one. Told to kit-coordinator.
- 2026-12-26T20:40Z client, pack and the test-only fence written on kit/t1753-card-windows (4a37020767). Trying: the pack made on both types (gh-52005596061, gh-52005602488), and the card way on the software driver with vgem on a trial branch.
- 2026-12-26T21:29Z The trial's client and pack are read whole and joined to the next build. Next: the pack's first run on a real machine, with one window for a few seconds, then the whole.
