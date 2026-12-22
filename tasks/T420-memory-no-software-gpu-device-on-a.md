---
id: T420
title: Memory: no software GPU device on a machine without a GPU
status: queued
owner: unassigned agent
area: kit
created: 2026-12-22
updated: 2026-12-22T04:16Z
---

## Goal

On a machine with no GPU, an app of ours does not load a software GPU device it never uses.

From the weekly performance review (T389): the shipped painter costs 30 MB more memory an app than the CPU painter there (186 against 156 MB) and 14 ms more to the first frame, because a software GPU device is loaded and never used. The spec found this on 2026-12-15 and said our platform would choose the CPU painter there; nothing does today.

It matters where there is no GPU by design: the agents' own desktops, and every virtual machine.

## Done when

- [ ] With no GPU device, an app starts on the CPU painter without loading the software GPU: memory and first frame measured before and after; with a GPU, nothing changes (drawnOn says gpu).
- [ ] A machine whose GPU appears late is thought through and written down: what the app does, and how one sees which painter is in use.
- [ ] Checked by the coordinator and on main.
