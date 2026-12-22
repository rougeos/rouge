---
id: T540
title: Remote machine: waiting jobs run in the order submitted
status: in-progress
owner: performance agent
area: kit
created: 2026-12-22
updated: 2026-12-22T16:17Z
---

## Goal

A bottleneck measured by the coordinator on 2026-12-22 at 16:17Z: the remote build machine had 2 jobs running and 10 waiting, and a job submitted at 16:01Z was still waiting while one from 16:12Z ran.

The cause, read in the tool: a waiting job polls for a free slot's lock, so the slot goes to whichever job polls first after it frees, not to the oldest.

With the account's workflow runners scarce (T492), every agent proves its work on this machine, so the order matters: a landing's proof can wait behind a probe.

Wanted: waiting jobs take a slot in the order they were submitted. And one step of priority, used only by the coordinator's word: a job marked as a landing's proof goes before the others that wait.

Also to answer with a measurement, not to build yet: what a third slot would need (the machine has 22 GB free and each slot holds about 11; a job's container may use 6.6 GB of memory).

## Done when

- [ ] Waiting jobs start in the order submitted, shown by a test of the job script with several waiters
- [ ] A landing's proof can be marked and goes first; the tool's help and kit/docs/remote.md say when that is allowed
- [ ] The list shows each waiting job's place
- [ ] What a third slot would cost in disk and memory, measured, as a line for the owner
