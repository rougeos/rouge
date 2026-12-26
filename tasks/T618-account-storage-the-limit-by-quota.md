---
id: T618
title: Account storage: the limit-by-quota design, tested in the background
status: queued
owner: coordinator
area: os
created: 2026-12-23
updated: 2026-12-23T05:05Z
---

## Goal

The owner chose (2026-12-23, answering T050, decision D404) to keep the resizing of a person's folder, and to keep testing the other design in the background: a limit by quota in place of a limit by size, where changing a limit moves nothing.

Where it stands (spec 31, section 5b, experiment E10): the refusal at the write is clean; with the folder's options as built it went read-only; with discard at every commit and single metadata it held in 12 runs of 12 with a margin of free space, and failed with none. Twelve runs are not a proof, and what fails is the failure the whole design exists to prevent.

This is background work: it takes no run of the build and no agent from work that unblocks someone. It ends in a recommendation to the owner, not in a change to the account service.

## Done when

- [ ] Measured: folders of several hundred GiB, and aging over many more sessions than four
- [ ] Measured: a power cut during a run at the limit, many times
- [ ] Measured: a partition that other things fill (an update, another account) while a folder is at its limit
- [ ] What a reader of the disk learns once the mapping passes discards is written down, with what the account service's spec said against it
- [ ] The owner has a recommendation with the numbers: replace the resizing, or stop testing
