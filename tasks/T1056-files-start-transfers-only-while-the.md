---
id: T1056
title: Files — Start transfers only while the session can accept work
status: queued
owner: Files transfers agent
area: apps
created: 2026-12-23
updated: 2026-12-23T21:21Z
blocked: Waiting for the public interface in Kit T1055. The controlled queue comparison can proceed independently after the T1043 writer update.
parent: T856
---

## Goal

T1053 found a first copy or move could start in the interval after a controlled host accepted Quit and before the worker received closing. T1055 covers a public answer at the point the first transfer is announced.

Keep one queue for Files. Register the work with the host before a producer starts. Respect an explicit refusal without dispatching a partial batch. A failure while updating a summary must never hide the result of an operation that has already committed.

## Done when

- [ ] With the public Kit answer, test the first job, a group, a retry and a conflict. If Quit already won, dispatch none of the new work. Preserve completed jobs and avoid stale summaries or hidden pending work.
- [ ] Verify browser closure, a later Quit request, Cancel, Finish, Stop, a committed operation and a late answer. Include jobs arriving while a question is open. Keep filenames out of the public summary.
- [ ] Check the app and Kit together on both Linux targets. Distinguish controlled queue checks from the installed window and Quit interaction in T856.

## Log

- 2026-12-23T21:21Z Kit confirmed that the first work announcement needs an answer. Later summary changes must leave admitted jobs running. Exercise a second request, cancellation, clearing the last job and a new first job while the old answer is late.
- 2026-12-23T21:21Z blocked: Waiting for the public interface in Kit T1055. The controlled queue comparison can proceed independently after the T1043 writer update.
