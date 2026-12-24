---
id: T1298
title: Files — Keep the bytes of finished files visible after Stop
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T07:04Z
parent: T797
---

## Goal

In T1294 a completed 32,768-byte file remained at the destination when Stop arrived between files. Both readers showed zero bytes. Keep the amount that the producer confirms across cancellation, retry and a late conflict.

Keep the existing handling of regular files and moves. Do not change the folder design, release folder commands or decide the fate of a partial folder.

## Done when

- [ ] Exercise Stop directly, through Quit and while a conflict reply is arriving. Count only confirmed bytes. Keep other jobs, registration, stale controls and speeds independent.
- [ ] Repeat the T1294 Linux case. Review regression checks, types and structure, then verify on the shared build on both Linux targets before landing.

## Log

- 2026-12-24T07:03Z started
- 2026-12-24T07:04Z Using the signed T1237 queue on 81b3b9c54. I will exercise direct Stop with a second active copy and a delayed conflict on Retry through Quit, first against the unmodified code. T1294 stays intact for independent comparison.
