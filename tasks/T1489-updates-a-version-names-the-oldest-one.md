---
id: T1489
title: Updates: a version names the oldest one it can follow, and an older computer goes over a step in between
status: queued
owner: os-coordinator
area: os
created: 2026-12-24
updated: 2026-12-24T18:42Z
---

## Goal

A computer that was off for months goes from an old version straight to the newest one. Some changes cannot be made in one such jump: a Mac's kernel that needs newer boot pieces (T261), or a new arrangement of a person's folder that the version before must still be able to read (T783).

So a version must be able to say which is the oldest one it can follow. A computer older than that takes the version in between first, by itself, and then the newest.

Nobody should have to know about it: Settings shows one update, and at most a second restart.

## Done when

- [ ] An image names the oldest version it can follow; sealing refuses a wrong one
- [ ] The updater takes the version in between first, found by its name, and says plainly what it does and why
- [ ] A test goes over a stepping stone, and shows that a computer that is new enough goes straight
- [ ] What is a stepping stone, and when one is needed, is written for those who publish a release
