---
id: T1489
title: Updates: a version names the oldest one it can follow, and an older computer goes over a step in between
status: in-progress
owner: t1489-step
area: os
created: 2026-12-24
updated: 2026-12-25T06:55Z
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

## Log

- 2026-12-25T06:53Z started
- 2026-12-25T06:53Z assigned: t1489-step
- 2026-12-25T06:54Z Design of one page written (a list of stepping stones carried by each image, found by version tag). Sent to the coordinator; no code yet. Found: the registry's pruning would remove a stepping stone after 30 days, so it has to keep the listed ones.
- 2026-12-25T06:55Z The design is read and accepted: an image lists the versions that an older computer must take first; the updater takes the first one it lacks, then goes on to the newest by itself after the restart.
  - If such a version cannot be found, nothing is installed and it says so. The newest is never taken instead.
  - It is the same mechanism as the change of a signing key in spec 21, not a second one. Building starts.
