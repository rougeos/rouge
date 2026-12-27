---
id: T2010
title: Task tool — Release the body of each finished task in the listener cache
status: done
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-27T08:40Z
parent: T2007
---

## Goal

Six listeners following areas used 315 MiB in total. On 2,000 generated tasks the T2007 proposal reduced one listener from 52.61 to 34.73 MiB by keeping only the fields of completed tasks. It still reads every changed file. Reopening restores the full text.

Review the small change for the listen command only. Keep other readers and the complete histories of unfinished tasks intact. No need to restart a running listener.

## Done when

- [x] Check notifications and saved positions on area, named and mixed subscriptions. Include a completed task that changes, reopens and receives a reply, partial files, rollback and a rename.
- [x] Run the task tool tests, measure the memory change and let coordinators know when their listeners will pick it up.

## Log

- 2026-12-27T08:40Z assigned: kit-coordinator
- 2026-12-27T08:40Z started
- 2026-12-27T08:40Z checked: Check notifications and saved positions on area, named and mixed subscriptions. Include a completed task that changes, reopens and receives a reply, partial files, rollback and a rename.
- 2026-12-27T08:40Z checked: Run the task tool tests, measure the memory change and let coordinators know when their listeners will pick it up.
- 2026-12-27T08:40Z done

## Result

On `main` as 7f5a10216: a listener keeps only the fields of a finished task.

- On this board of 2,010 tasks one reading takes 42 MB of memory and not 57. The replay of T2007 gave 34.8 and 52.9 MiB on made-up tasks.
- The replay compared every notification and saved position, for areas, named tasks and both, with half written files, an older file coming back and a rename. A test of the tool's own reopens a finished task under a running listener; it is red when the text does not come back.
- All 67 tests of the tool are green. A listener has the change from its next start.
