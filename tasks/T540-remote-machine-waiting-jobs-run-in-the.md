---
id: T540
title: Remote machine: waiting jobs run in the order submitted
status: in-progress
owner: performance agent
area: kit
created: 2026-12-22
updated: 2026-12-22T16:27Z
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

## Log

- 2026-12-22T16:27Z Found by the performance agent and checked by the coordinator: 'the machine cannot be reached' was the remote-access tool refusing a new window, since our session there was at its limit of 64: 56 of them left over a day ago by the agent of a finished task (T180), which our own sweep never closes because it only closes the tool's own windows. Our tool reads any failure as unreachable. The coordinator allowed closing those 56 leftovers of ours (each inspected first, anything with a running process left alone; nothing else on the machine touched). The tool will say when the session is full, retry reads, never submit a run twice, and sweep any idle window of ours older than a day.
