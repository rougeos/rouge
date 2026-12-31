---
id: T2958
title: Dev environments: a command that is ended while it starts must not run
status: done
owner: os-coordinator
area: os
created: 2026-12-31
updated: 2026-12-31T21:56Z
---

## Goal

When an app asks an environment to run a command and ends it again at once, the command must not run.

A check of this (EE40, "an end while it starts ends it") is red now and then on arm64, also without any new change. It is not known yet if the check is unsteady or if the service at times lets the command run.

It matters for image 36, which has the service in it.

## Done when

- [x] How often it is red is measured, and the cause is shown
- [x] The service or the check is repaired, and the row is green in a long series

## Log

- 2026-12-31T12:46Z started
- 2026-12-31T13:30Z Cause shown: it is the check, not the service. It sent the end 0.2 s after the call was taken, and the environment can start in less, so the command had already run.
  - One case alone, unchanged service: red 14 of 107 idle, 0 of 99 under load. With the end sent at once: 0 of 150 idle, 0 of 175 under load; a service changed to ignore the end is red 47 of 47.
  - The end at every age of the engine's call (test build, idle and loaded, about 100) left no command running.
- 2026-12-31T13:30Z checked: How often it is red is measured, and the cause is shown
- 2026-12-31T13:39Z Repaired in the check (local commit on base/env-early-end): an early signal goes as soon as the call is taken. The whole environments test passed once with it on arm64. 'Unlinked while it starts' does not have the fault: 0 of 93 idle and 0 of 43 under load.
- 2026-12-31T13:39Z checked: The service or the check is repaired, and the row is green in a long series
- 2026-12-31T13:39Z assigned: os-coordinator
- 2026-12-31T13:39Z Read and taken into the branch of image 36 (2626650b21). The fault was in the check and not in the system: it sent the end a fixed moment later, and by then the program had at times run. It was red 14 times in 107 and is now green 150 times in 150, and it still goes red when the service ignores an end. It closes when image 36 is on main.
- 2026-12-31T21:56Z done

## Result

On main with image 36 (ac8e24c499). The fault was in the check, not in the system: it sent the end a moment too late. It was red 14 times in 107 and is now green 150 times in 150, and it still goes red when the service ignores an end.
