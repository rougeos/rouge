---
id: T420
title: Memory: no software GPU device on a machine without a GPU
status: queued
owner: unassigned
area: kit
created: 2026-12-22
updated: 2026-12-22T04:58Z
---

## Goal

On a machine with no GPU, an app of ours does not load a software GPU device it never uses.

From the weekly performance review (T389): the shipped painter costs 30 MB more memory an app than the CPU painter there (186 against 156 MB) and 14 ms more to the first frame, because a software GPU device is loaded and never used. The spec found this on 2026-12-15 and said our platform would choose the CPU painter there; nothing does today.

It matters where there is no GPU by design: the agents' own desktops, and every virtual machine.

## Done when

- [ ] With no GPU device, an app starts on the CPU painter without loading the software GPU: memory and first frame measured before and after; with a GPU, nothing changes (drawnOn says gpu).
- [ ] A machine whose GPU appears late is thought through and written down: what the app does, and how one sees which painter is in use.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-22T04:37Z From the image's gate: a shell piece on a machine with no GPU draws on the software GPU, and writes about 40 lines of GPU probing into the session's journal at each start. Part of this task's ground: what a piece needs the GPU path for, and whether it can do without.
- 2026-12-22T04:58Z assigned: unassigned
