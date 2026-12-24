---
id: T1349
title: Store — Check the install, update and removal controllers in the disposable image test
status: in-progress
owner: Store and Settings agent
area: apps
created: 2026-12-24
updated: 2026-12-24T08:57Z
parent: T851
---

## Goal

The image test F14 drives the service directly. T1330 exercises the read-only clients. Use the real Store controller and Kit client for one full sequence with the local F14 source and test app on a disposable system.

Prepare a reproducible offline rehearsal first. Arrange the two builds and verification with OS T1335. Keep this separate from T1330, real accounts, app permissions and design review.

## Done when

- [ ] From the ninth build reproduce one Install, one Update and one Remove with generated F14 replies and the actual controller. Check the intended build, installation identities, results and fresh inventory. Refuse a wrong source, app, build, stale job, incomplete evidence or timeout before treating the trial as successful.
- [ ] Agree on an isolated guest entry point and its build inputs with OS. Repeat the offline checks, review the exact code and hand off the bounded test for the disposable image only. Report the actual architectures and results separately from the service test and any window checks.

## Log

- 2026-12-24T08:57Z started
