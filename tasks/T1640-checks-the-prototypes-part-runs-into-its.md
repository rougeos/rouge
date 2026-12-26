---
id: T1640
title: Checks: the prototypes part runs into its time limit
status: in-progress
owner: t203-design-round
area: kit
created: 2026-12-26
updated: 2026-12-26T12:37Z
---

## Goal

The part of the behaviour checks that opens the app prototypes is stopped by its own time limit, and what it had not yet checked is then missing.

It took 278 to 299 seconds in every run read on 2026-12-26, and its limit is 300. On main's run of the twenty-sixth build it was stopped on x86_64, and in one hosted job on arm64.

First the limit is raised, so that a run says what it found. Then the part is made shorter or cut in two: it opens some twenty windows one after another, and the notifications and the Control Center on black added about a minute.

## Done when

- [x] The limit leaves room: at least a third more than the longest time read
- [ ] The part takes under four minutes, or is two parts, with the same checks
- [ ] The table of the parts in kit/docs/ci.md says today's times

## Log

- 2026-12-26T12:35Z checked: The limit leaves room: at least a third more than the longest time read
- 2026-12-26T12:35Z On main in 28044cfaf: the limit is 420 s. In the same commit the desktop checks' warm-up waits up to 90 s for the graphics library, so that a slow first start no longer fails the step after it.
- 2026-12-26T12:36Z assigned: t203-design-round
- 2026-12-26T12:37Z Taken. First the measure: how long each group of checks takes, and how much of it is fixed sleeps, waits, and windows starting. It runs on the build machine at the head of main; the plan goes to the coordinator from its figures.
