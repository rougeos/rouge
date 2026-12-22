---
id: T456
title: Remote build machine: kit's disk use is bounded by the tool, not by hand
status: queued
owner: unassigned
area: kit
created: 2026-12-22
updated: 2026-12-22T08:28Z
---

## Goal

On 2026-12-22 the remote build machine refused a kit job: 14 GB free, and no run starts under 15. Every agent's quick Linux check goes through that machine, so all of them were stopped at once.

Measured by the coordinator: kit used 62 GB there, against the 30 GB that kit/docs/remote.md says it keeps to.

- Each of the two slots held 24 to 25 GB: 14 GB of folders that agents' runs had left under the slot's build/ (cargo output folders and renderer checkouts of tasks finished days ago), 8 GB of the framework's target, 2 GB of the compositor's.
- kit's shared folder held 13 GB, of which cargo's home is 12.5 GB where the document says about 1.

The coordinator removed by hand the cargo output folders and old renderer checkouts of finished tasks (16 folders): free disk went from 14 to 27 GB. That is a clean by hand, not a fix: nothing stops it filling again.

## Done when

- [ ] The tool keeps kit within a stated bound by itself: a slot's build/ leftovers older than a few days are removed before a run (or a run's own scratch is removed when it ends), and cargo's home is bounded.
- [ ] remote list prints kit's own use beside the free disk, and kit/docs/remote.md states the true figures.
- [ ] Checked by the coordinator and on main.
